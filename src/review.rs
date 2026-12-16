//! `didact <fichier> --review` : relecture pédagogique (prototype).
//!
//! Didact mesure sur la timeline ce qu'une IA voit mal en lisant le fichier : figures qui
//! arrivent ensemble, mouvements simultanés, temps laissé après une animation ou une question,
//! vitesse de lecture des sous-titres, texte affiché qui répète le commentaire…
//!
//! Ce sont des **observations, pas des fautes** : beaucoup de figures d'un coup peut être juste
//! (ouverture d'un chapitre). Chaque observation cite le critère de la grille qu'elle éclaire ;
//! c'est à l'auteur, ou à une IA qui a le contexte, de juger.
//!
//! Annotations (commentaires `#`, le langage ne change pas) :
//! - `# grille : intuition` : profil de la vidéo (rappelé dans la sortie) ;
//! - `# voulu : raison` sur la ligne avant un bloc de timeline (ou dans le bloc) ou avant une
//!   figure : les observations de ce moment, ou sur cette figure, ne sont plus montrées ;
//!   la raison est donnée dans la sortie JSON.
//!
//! Les seuils ne servent qu'à choisir quoi montrer ; ils sont à régler sur des vidéos réelles.

use crate::ast::{PropValue, StartItem, TimelineAction};
use crate::resolver::{fmt_value, ResolvedDocument};
use crate::runtime::{animation, Timeline};
use std::collections::{HashMap, HashSet};

/// Profils connus (voir le document « Grilles Didact »)
pub const PROFILES: &[&str] = &["intuition", "rigoureux", "illustre", "algorithme", "exercice"];

// Seuils (points de départ)
const READING_WORDS_PER_S: f64 = 3.5;
const QUESTION_THINK_S: f64 = 1.5;
const CALM_AFTER_S: f64 = 0.5;
const DEAD_TIME_S: f64 = 5.0;
/// Déplacements indépendants (pas ensemble) au même moment
const MANY_MOVING: usize = 3;
const MANY_ARRIVALS: usize = 5;
const LONG_PART_S: f64 = 180.0;
const FORGOTTEN_S: f64 = 60.0;
const HOOK_S: f64 = 30.0;

/// Une observation : un moment, ce qui a été mesuré, et le critère de la grille concerné
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    pub time: f64,
    pub line: Option<usize>,
    /// Nom court de la mesure : "arrivees", "mouvements", "calme", "temps_mort", "lecture", …
    pub measure: &'static str,
    /// Numéros des critères de la grille
    pub criteria: &'static [u8],
    pub figures: Vec<String>,
    pub message: String,
}

/// Un `# voulu : raison` lu dans le fichier
#[derive(Debug, Clone, PartialEq)]
pub struct Intended {
    pub line: usize,
    /// Instant du bloc concerné, ou None si c'est une figure
    pub time: Option<f64>,
    pub figure: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct Review {
    pub profile: Option<String>,
    pub duration: f64,
    pub observations: Vec<Observation>,
    pub intended: Vec<Intended>,
    /// Observations tues par un `# voulu`
    pub silenced: usize,
}

/// Un mouvement : figure (ou paramètre), début, fin, ligne
struct Motion {
    figure: String,
    start: f64,
    end: f64,
    line: usize,
    kind: MotionKind,
    /// Nom de l'animation (move, to, transform…)
    anim: String,
}

/// Ce que l'œil doit faire pendant un mouvement
#[derive(Debug, Clone, Copy, PartialEq)]
enum MotionKind {
    /// Se déplace (move, rotate, scale, follow, slide, swap, paramètre qui ne change qu'une
    /// position) : plusieurs figures liées qui se déplacent ensemble se suivent facilement
    Displace,
    /// Change de valeur ou de forme (transform, paramètre qui change une courbe ou un nombre) :
    /// chacune demande d'être regardée
    Change,
    /// Mise en valeur (color, fill), apparition ou disparition : ne compte pas
    Other,
}

/// Propriétés qui ne font que placer une figure
const POSITION_KEYS: &[&str] = &["pos", "center", "from", "to", "start", "end", "around", "offset", "rotate", "anchor"];

fn motion_kind(anim: &str, figure: &str, param_kinds: &HashMap<String, MotionKind>) -> MotionKind {
    match anim {
        "move" | "rotate" | "rotate3d" | "scale" | "follow" | "slidein" | "slideout" | "swap" => MotionKind::Displace,
        "transform" => MotionKind::Change,
        "to" => param_kinds.get(figure).copied().unwrap_or(MotionKind::Change),
        _ => MotionKind::Other,
    }
}

/// Mots d'un texte, sans formules LaTeX ni `#{...}`
fn plain_words(text: &str) -> Vec<String> {
    let mut out = String::new();
    let mut in_math = false;
    let mut depth = 0;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '$' {
            in_math = !in_math;
        } else if c == '#' && chars.get(i + 1) == Some(&'{') {
            depth += 1;
            i += 1;
        } else if c == '}' && depth > 0 {
            depth -= 1;
        } else if !in_math && depth == 0 {
            out.push(c);
        }
        i += 1;
    }
    out.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-'))
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

fn fmt_time(t: f64) -> String {
    let s = t.max(0.0);
    format!("{}:{:04.1}", (s / 60.0).floor() as u64, s % 60.0)
}

fn fmt_num(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

fn short(text: &str) -> String {
    let t: String = text.chars().take(60).collect();
    if text.chars().count() > 60 {
        format!("{}…", t.trim_end())
    } else {
        t
    }
}

fn median(v: &mut [usize]) -> usize {
    if v.is_empty() {
        return 0;
    }
    v.sort();
    v[v.len() / 2]
}

/// Profil (`# grille : x`) et moments voulus (`# voulu : raison`)
fn annotations(source: &str, doc: &ResolvedDocument) -> (Option<String>, Vec<Intended>) {
    let lines: Vec<&str> = source.lines().collect();
    let comment = |l: &str| l.trim_start().strip_prefix('#').map(|r| r.trim().to_string());
    let mut profile = None;
    let mut intended = Vec::new();

    // Blocs de timeline : (ligne du timestamp, ligne de l'accolade fermante, instant)
    let mut blocks: Vec<(usize, usize, f64)> = Vec::new();
    for ev in &doc.timeline {
        let mut close = ev.line;
        for (k, l) in lines.iter().enumerate().skip(ev.line.saturating_sub(1)) {
            if l.trim() == "}" {
                close = k + 1;
                break;
            }
        }
        blocks.push((ev.line, close, ev.timestamp));
    }
    let figure_lines: HashMap<usize, &str> = doc.figures.iter().map(|f| (f.line, f.name.as_str())).collect();

    for (k, l) in lines.iter().enumerate() {
        let line = k + 1;
        let Some(c) = comment(l) else { continue };
        let lower = c.to_lowercase();
        if let Some(rest) = lower.strip_prefix("grille") {
            let name = rest.trim_start().trim_start_matches(':').trim();
            if !name.is_empty() && profile.is_none() {
                profile = Some(name.to_string());
            }
            continue;
        }
        let Some(rest) = c.strip_prefix("voulu").or_else(|| c.strip_prefix("Voulu")) else { continue };
        let reason = rest.trim_start().trim_start_matches(':').trim().to_string();
        // Dans un bloc ?
        if let Some(b) = blocks.iter().find(|b| b.0 < line && line < b.1) {
            intended.push(Intended { line, time: Some(b.2), figure: None, reason });
            continue;
        }
        // Sinon : la prochaine ligne de code
        let next = (k + 1..lines.len()).find(|&j| {
            let t = lines[j].trim();
            !t.is_empty() && !t.starts_with('#')
        });
        let Some(j) = next else { continue };
        let next_line = j + 1;
        if let Some(b) = blocks.iter().find(|b| b.0 == next_line) {
            intended.push(Intended { line, time: Some(b.2), figure: None, reason });
        } else if let Some(name) = figure_lines.get(&next_line) {
            intended.push(Intended { line, time: None, figure: Some(name.to_string()), reason });
        }
    }
    (profile, intended)
}

/// Relecture complète d'un source. Erreurs : celles du chargement (à corriger avec --check).
pub fn review(source: &str, lang: Option<&str>) -> Result<Review, Vec<String>> {
    let (doc, timeline) = crate::load(source)?;
    let (profile, intended) = annotations(source, &doc);
    let mut obs = observe(&doc, &timeline, lang);

    let before = obs.len();
    obs.retain(|o| {
        !intended.iter().any(|i| {
            i.time.is_some_and(|t| (t - o.time).abs() < 1e-6)
                || i.figure.as_ref().is_some_and(|f| o.figures.contains(f))
        })
    });
    let silenced = before - obs.len();
    obs.sort_by(|a, b| a.time.total_cmp(&b.time));
    Ok(Review { profile, duration: timeline.duration(), observations: obs, intended, silenced })
}

fn observe(doc: &ResolvedDocument, timeline: &Timeline, lang: Option<&str>) -> Vec<Observation> {
    let mut out = Vec::new();
    let duration = timeline.duration();
    let figs: HashMap<&str, &crate::resolver::ResolvedFigure> = doc.figures.iter().map(|f| (f.name.as_str(), f)).collect();
    let members = |name: &str| -> usize {
        match figs.get(name) {
            Some(f) if f.ftype == "group" => match f.properties.get("items") {
                Some(PropValue::List(items)) => items.len().max(1),
                _ => 1,
            },
            _ => 1,
        }
    };

    // ── Mouvements, arrivées, sorties ──
    let mut motions: Vec<Motion> = Vec::new();
    // (instant, ligne, figures lancées)
    let mut arrivals: Vec<(f64, usize, Vec<String>)> = Vec::new();
    // (instant, figures retirées)
    let mut removals: Vec<(f64, usize)> = Vec::new();
    // dernier usage de chaque figure
    let mut last_use: HashMap<String, f64> = HashMap::new();
    let mut started_at: HashMap<String, (f64, usize)> = HashMap::new();
    let mut gone_at: HashMap<String, f64> = HashMap::new();
    // instant → figures dont on change la couleur (mise en valeur)
    let mut highlights: Vec<(f64, String)> = Vec::new();

    // Un paramètre qui n'apparaît que dans des positions déplace ; sinon il change une forme ou un nombre
    let mut param_kinds: HashMap<String, MotionKind> = HashMap::new();
    // figures dessinées à partir de chaque paramètre
    let mut param_figs: HashMap<String, HashSet<String>> = HashMap::new();
    for (p, _) in &doc.params {
        let mut kind = None;
        for f in &doc.figures {
            for (key, v) in &f.properties {
                let mentions = format!("{:?}", v).split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|w| w == p);
                if mentions {
                    param_figs.entry(p.clone()).or_default().insert(f.name.clone());
                    let k = if POSITION_KEYS.contains(&key.as_str()) { MotionKind::Displace } else { MotionKind::Change };
                    if kind != Some(MotionKind::Change) {
                        kind = Some(k);
                    }
                }
            }
        }
        param_kinds.insert(p.clone(), kind.unwrap_or(MotionKind::Other));
    }

    for ev in &doc.timeline {
        let t = ev.timestamp;
        let mut started = Vec::new();
        let mut removed = 0;
        for la in &ev.actions {
            match &la.action {
                TimelineAction::Start(items) => {
                    for item in items {
                        if let StartItem::Figure { name, anim } = item {
                            started.push(name.clone());
                            last_use.insert(name.clone(), t);
                            started_at.insert(name.clone(), (t, la.line));
                            gone_at.remove(name);
                            if let Some(call) = anim {
                                if let Ok((_, d, _)) = animation::parse_call(call) {
                                    last_use.insert(name.clone(), t + d);
                                }
                            }
                        }
                    }
                }
                TimelineAction::End(items) => {
                    for item in items.iter().filter(|i| !i.audio) {
                        removed += members(&item.name);
                        gone_at.insert(item.name.clone(), t);
                    }
                }
                TimelineAction::Destroy(names) => {
                    for n in names {
                        removed += members(n);
                        gone_at.insert(n.clone(), t);
                    }
                }
                TimelineAction::Anim(items) => {
                    for item in items {
                        let mut s = t;
                        for call in &item.calls {
                            let d = animation::parse_call(call).map(|(_, d, _)| d).unwrap_or(0.0);
                            if call.name == "color" || call.name == "glow" {
                                highlights.push((s, item.figure.clone()));
                            }
                            let kind = motion_kind(&call.name, &item.figure, &param_kinds);
                            motions.push(Motion {
                                figure: item.figure.clone(),
                                start: s,
                                end: s + d,
                                line: call.line,
                                kind,
                                anim: call.name.clone(),
                            });
                            s += d;
                        }
                        last_use.insert(item.figure.clone(), s);
                    }
                }
                TimelineAction::Comment(_) => {}
            }
        }
        if !started.is_empty() {
            arrivals.push((t, ev.line, started));
        }
        if removed > 0 {
            removals.push((t, removed));
        }
    }

    // 1. Arrivées simultanées (critères 3, 1)
    let counts: Vec<usize> = arrivals.iter().map(|a| a.2.iter().map(|n| members(n)).sum()).collect();
    let typical = median(&mut counts.clone()).max(1);
    for ((t, line, names), n) in arrivals.iter().zip(&counts) {
        if *n >= MANY_ARRIVALS && *n >= 2 * typical {
            out.push(Observation {
                time: *t,
                line: Some(*line),
                measure: "arrivees",
                criteria: &[3, 1],
                figures: names.clone(),
                message: format!(
                    "{} figures apparaissent en même temps (d'habitude {} dans cette vidéo) : sait-on où regarder ?",
                    n, typical
                ),
            });
        }
    }

    // 2. Mouvements simultanés (critères 3, 11). Des figures liées qui se déplacent ensemble (même
    // animation, même début, même durée) se suivent comme une seule ; ce qui change de valeur ou de
    // forme demande chacun un regard.
    let mut reported_until = -1.0;
    let mut starts: Vec<&Motion> = motions.iter().filter(|m| m.end > m.start && m.kind != MotionKind::Other).collect();
    starts.sort_by(|a, b| a.start.total_cmp(&b.start));
    for m in &starts {
        if m.start < reported_until {
            continue;
        }
        let t = m.start + 1e-6;
        let now: Vec<&Motion> = starts.iter().copied().filter(|o| o.start <= t && t < o.end).collect();
        // Changements liés : même début, même durée, et une figure en commun (deux coefficients
        // d'un même polynôme) ; un seul paramètre qui pilote une courbe et un nombre ne compte
        // qu'une fois, puisque c'est une seule animation
        let touched = |o: &Motion| -> HashSet<String> {
            let mut set = param_figs.get(&o.figure).cloned().unwrap_or_default();
            set.insert(o.figure.clone());
            set
        };
        let mut linked: Vec<(i64, i64, HashSet<String>, Vec<String>)> = Vec::new();
        for o in now.iter().filter(|o| o.kind == MotionKind::Change) {
            let (s0, d0) = ((o.start * 1000.0).round() as i64, ((o.end - o.start) * 1000.0).round() as i64);
            let set = touched(o);
            match linked.iter_mut().find(|g| g.0 == s0 && g.1 == d0 && !g.2.is_disjoint(&set)) {
                Some(g) => {
                    g.2.extend(set);
                    if !g.3.contains(&o.figure) {
                        g.3.push(o.figure.clone());
                    }
                }
                None => linked.push((s0, d0, set, vec![o.figure.clone()])),
            }
        }
        let changing: Vec<String> = linked.iter().map(|g| g.3.join("+")).collect();
        // Groupes de déplacements : (animation, début, durée)
        let mut groups: Vec<(String, i64, i64, Vec<String>)> = Vec::new();
        for o in now.iter().filter(|o| o.kind == MotionKind::Displace) {
            let key = (o.anim.clone(), (o.start * 1000.0).round() as i64, ((o.end - o.start) * 1000.0).round() as i64);
            match groups.iter_mut().find(|g| g.0 == key.0 && g.1 == key.1 && g.2 == key.2) {
                Some(g) => g.3.push(o.figure.clone()),
                None => groups.push((key.0, key.1, key.2, vec![o.figure.clone()])),
            }
        }
        let message = if changing.len() >= 2 {
            Some(format!(
                "{} éléments changent de valeur ou de forme en même temps ({}) : si le but est de voir leur changement, l'œil ne peut en suivre qu'un",
                changing.len(),
                changing.join(", ")
            ))
        } else if changing.len() == 1 && !groups.is_empty() {
            let moving: Vec<String> = groups.iter().map(|g| g.3.join("+")).collect();
            Some(format!(
                "'{}' change pendant que {} {} : regarde-t-on le changement ou le déplacement ?",
                changing[0],
                moving.join(", "),
                if now.iter().filter(|o| o.kind == MotionKind::Displace).count() > 1 { "se déplacent" } else { "se déplace" }
            ))
        } else if groups.len() >= MANY_MOVING {
            let moving: Vec<String> = groups.iter().map(|g| g.3.join("+")).collect();
            Some(format!(
                "{} déplacements indépendants en même temps ({}) : l'œil peut-il tout suivre ?",
                groups.len(),
                moving.join(", ")
            ))
        } else {
            None
        };
        if let Some(message) = message {
            reported_until = now.iter().map(|o| o.end).fold(t, f64::max);
            let mut names: Vec<String> = now.iter().map(|o| o.figure.clone()).collect();
            names.sort();
            names.dedup();
            out.push(Observation { time: m.start, line: Some(m.line), measure: "mouvements", criteria: &[3, 11], figures: names, message });
        }
    }

    // Instants où quelque chose change : blocs (s'ils font quelque chose de visible) et débuts d'animation
    let mut changes: Vec<(f64, String)> = Vec::new();
    for (t, _, names) in &arrivals {
        for n in names {
            changes.push((*t, n.clone()));
        }
    }
    for m in &motions {
        changes.push((m.start, m.figure.clone()));
    }
    changes.sort_by(|a, b| a.0.total_cmp(&b.0));

    // 3. Calme après une animation (critères 18, 11)
    for m in motions.iter().filter(|m| m.end - m.start >= 1.0) {
        let next = changes.iter().find(|(t, f)| *t >= m.end - 1e-6 && *f != m.figure);
        // Un changement déjà commencé pendant l'animation n'est pas « après »
        if let Some((t, f)) = next {
            let gap = t - m.end;
            let busy = motions.iter().any(|o| o.figure != m.figure && o.start < m.end - 1e-6 && o.end > m.end);
            if gap < CALM_AFTER_S && !busy {
                out.push(Observation {
                    time: m.end,
                    line: Some(m.line),
                    measure: "calme",
                    criteria: &[18, 11],
                    figures: vec![m.figure.clone(), f.clone()],
                    message: format!(
                        "'{}' finit de bouger et '{}' change {} s après : le temps de regarder le résultat ?",
                        m.figure,
                        f,
                        fmt_num(gap)
                    ),
                });
            }
        }
    }

    // Commentaires dans la langue choisie
    let li = timeline.lang_index(lang);
    let comments: Vec<(f64, usize, String)> = timeline
        .comments()
        .iter()
        .map(|c| (c.t, c.line, c.texts.get(li).or(c.texts.first()).cloned().unwrap_or_default()))
        .collect();
    let comment_end = |i: usize| comments.get(i + 1).map(|c| c.0).unwrap_or(duration);

    // 4. Vitesse de lecture des sous-titres (critère 18)
    for (i, (t, line, text)) in comments.iter().enumerate() {
        let words = plain_words(text).len();
        let shown = comment_end(i) - t;
        if words >= 4 && shown > 0.0 && words as f64 / shown > READING_WORDS_PER_S {
            out.push(Observation {
                time: *t,
                line: Some(*line),
                measure: "lecture",
                criteria: &[18],
                figures: vec![],
                message: format!(
                    "« {} » : {} mots affichés {} s ({} mots/s, au-delà de {} se lit mal ; une voix off allonge le temps si besoin)",
                    short(text),
                    words,
                    fmt_num(shown),
                    fmt_num(words as f64 / shown),
                    fmt_num(READING_WORDS_PER_S)
                ),
            });
        }
    }

    // 5. Question sans temps de réflexion (critère 8)
    for (i, (t, line, text)) in comments.iter().enumerate() {
        if !text.trim_end().ends_with('?') {
            continue;
        }
        let reading = plain_words(text).len() as f64 / READING_WORDS_PER_S;
        let think = comment_end(i) - t - reading;
        if think < QUESTION_THINK_S && comment_end(i) < duration {
            out.push(Observation {
                time: *t,
                line: Some(*line),
                measure: "question",
                criteria: &[8],
                figures: vec![],
                message: format!(
                    "question « {} » : environ {} s pour y penser avant la suite ; si c'est une vraie question, laisser au moins {} s",
                    short(text),
                    fmt_num(think.max(0.0)),
                    fmt_num(QUESTION_THINK_S)
                ),
            });
        }
    }

    // 6. Accroche : une question dans les 30 premières secondes (critère 14)
    if duration > 2.0 * HOOK_S && !comments.iter().any(|(t, _, c)| *t <= HOOK_S && c.trim_end().ends_with('?')) {
        out.push(Observation {
            time: 0.0,
            line: None,
            measure: "accroche",
            criteria: &[14],
            figures: vec![],
            message: "aucune question posée dans les 30 premières secondes : le début donne-t-il une raison précise de regarder ?".into(),
        });
    }

    // 7. Temps morts (critère 18) : rien ne bouge, rien de nouveau, et le sous-titre est lu
    let mut points: Vec<f64> = Vec::new();
    for (t, _) in &changes {
        points.push(*t);
    }
    for (t, _, _) in &comments {
        points.push(*t);
    }
    for (t, _) in &removals {
        points.push(*t);
    }
    points.sort_by(f64::total_cmp);
    points.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let mut busy_until = motions.iter().filter(|m| m.start <= a + 1e-6 && m.end > a).map(|m| m.end).fold(a, f64::max);
        if let Some((ct, _, text)) = comments.iter().rev().find(|c| c.0 <= a + 1e-6) {
            busy_until = busy_until.max(ct + plain_words(text).len() as f64 / 2.5);
        }
        let idle = b - busy_until;
        if idle > DEAD_TIME_S {
            out.push(Observation {
                time: busy_until,
                line: None,
                measure: "temps_mort",
                criteria: &[18],
                figures: vec![],
                message: format!("{} s sans mouvement ni nouveau commentaire, jusqu'à {}", fmt_num(idle), fmt_time(b)),
            });
        }
    }

    // 8. Texte affiché qui répète le commentaire (critère 12)
    for (i, (t, line, text)) in comments.iter().enumerate() {
        let said: HashSet<String> = plain_words(text).into_iter().filter(|w| w.chars().count() >= 3).collect();
        if said.len() < 4 {
            continue;
        }
        let at = (t + comment_end(i)) / 2.0;
        let frame = timeline.frame_at(at, lang);
        for f in frame.visible.iter().filter(|f| f.ftype == "text") {
            let Some(content) = f.properties.get("content").map(fmt_value) else { continue };
            let shown: HashSet<String> = plain_words(&content).into_iter().filter(|w| w.chars().count() >= 3).collect();
            // Un titre court prononcé aide plutôt (grille, critère 12) : seulement des phrases
            if shown.len() < 7 {
                continue;
            }
            let common = shown.intersection(&said).count() as f64 / shown.len() as f64;
            if common >= 0.7 {
                out.push(Observation {
                    time: *t,
                    line: Some(*line),
                    measure: "texte_lu",
                    criteria: &[12],
                    figures: vec![f.name.clone()],
                    message: format!(
                        "le texte '{}' répète le commentaire ({} % des mots) : l'écran pourrait compléter la voix plutôt que la répéter",
                        f.name,
                        (common * 100.0).round()
                    ),
                });
            }
        }
    }

    // 9. Figure oubliée à l'écran (critères 1, 5)
    let referenced: HashSet<String> = {
        let mut s = HashSet::new();
        for f in &doc.figures {
            for v in f.properties.values() {
                for w in format!("{:?}", v).split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                    if w != f.name {
                        s.insert(w.to_string());
                    }
                }
            }
        }
        s
    };
    for (name, (t0, line)) in &started_at {
        let Some(f) = figs.get(name.as_str()) else { continue };
        if referenced.contains(name) || f.ftype == "group" {
            continue;
        }
        let last = last_use.get(name).copied().unwrap_or(*t0);
        let gone = gone_at.get(name).copied().unwrap_or(duration);
        let idle = gone - last;
        let newcomers: usize = arrivals.iter().filter(|a| a.0 > last && a.0 < gone).map(|a| a.2.len()).sum();
        if idle > FORGOTTEN_S && newcomers >= 6 {
            out.push(Observation {
                time: last,
                line: Some(*line),
                measure: "oubliee",
                criteria: &[1, 5],
                figures: vec![name.clone()],
                message: format!(
                    "'{}' reste à l'écran {} s après son dernier usage, pendant que {} figures arrivent : sert-elle encore ?",
                    name,
                    fmt_num(idle),
                    newcomers
                ),
            });
        }
    }

    // 10. Découpage en parties (critère 13) : un « vidage d'écran » = au moins 3 figures retirées
    let mut cuts: Vec<f64> = vec![0.0];
    cuts.extend(removals.iter().filter(|r| r.1 >= 3).map(|r| r.0));
    cuts.push(duration);
    for w in cuts.windows(2) {
        if w[1] - w[0] > LONG_PART_S {
            out.push(Observation {
                time: w[0],
                line: None,
                measure: "partie_longue",
                criteria: &[13],
                figures: vec![],
                message: format!(
                    "{} s sans changement d'écran (jusqu'à {}) : une partie qu'on peut revoir seule ?",
                    fmt_num(w[1] - w[0]),
                    fmt_time(w[1])
                ),
            });
        }
    }

    // 11. Musique (critère 21)
    for seg in timeline.audio_segments() {
        if seg.looping && seg.volume > 0.4 {
            out.push(Observation {
                time: seg.start,
                line: None,
                measure: "musique",
                criteria: &[21],
                figures: vec![seg.file.clone()],
                message: format!(
                    "piste en boucle '{}' au volume {} : reste-t-elle nettement sous la voix, surtout pendant les passages denses ?",
                    seg.file,
                    fmt_num(seg.volume)
                ),
            });
        }
    }

    // Mise en valeur au retour sur une figure (critère 3) : non mesurée pour l'instant
    let _ = highlights;
    out
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

impl Review {
    pub fn to_json(&self) -> String {
        let obs: Vec<String> = self
            .observations
            .iter()
            .map(|o| {
                format!(
                    "{{\"time\": {:.3}, \"line\": {}, \"measure\": \"{}\", \"criteria\": [{}], \"figures\": [{}], \"message\": {}}}",
                    o.time,
                    o.line.map(|l| l.to_string()).unwrap_or_else(|| "null".into()),
                    o.measure,
                    o.criteria.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", "),
                    o.figures.iter().map(|f| json_str(f)).collect::<Vec<_>>().join(", "),
                    json_str(&o.message)
                )
            })
            .collect();
        let intended: Vec<String> = self
            .intended
            .iter()
            .map(|i| {
                format!(
                    "{{\"line\": {}, \"time\": {}, \"figure\": {}, \"reason\": {}}}",
                    i.line,
                    i.time.map(|t| format!("{:.3}", t)).unwrap_or_else(|| "null".into()),
                    i.figure.as_ref().map(|f| json_str(f)).unwrap_or_else(|| "null".into()),
                    json_str(&i.reason)
                )
            })
            .collect();
        format!(
            "{{\"profile\": {}, \"duration\": {:.3}, \"observations\": [\n  {}\n], \"intended\": [{}], \"silenced\": {}}}",
            self.profile.as_ref().map(|p| json_str(p)).unwrap_or_else(|| "null".into()),
            self.duration,
            obs.join(",\n  "),
            intended.join(", "),
            self.silenced
        )
    }

    pub fn to_text(&self, filename: &str) -> String {
        let mut s = format!(
            "Relecture pédagogique de {} ({}, grille : {})\n",
            filename,
            fmt_time(self.duration),
            self.profile.as_deref().unwrap_or("aucune")
        );
        if let Some(p) = &self.profile {
            if !PROFILES.contains(&p.as_str()) {
                s.push_str(&format!("  (grille « {} » inconnue ; connues : {})\n", p, PROFILES.join(", ")));
            }
        }
        s.push_str("Observations, pas des fautes : à juger selon le contexte. `# voulu : raison` avant un bloc le fait taire.\n\n");
        if self.observations.is_empty() {
            s.push_str("  rien à signaler\n");
        }
        for o in &self.observations {
            let crit = o.criteria.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", ");
            let line = o.line.map(|l| format!("ligne {}", l)).unwrap_or_default();
            s.push_str(&format!("  {:>7}  {:<10} [critère {}] {}\n", fmt_time(o.time), line, crit, o.message));
        }
        if self.silenced > 0 {
            s.push_str(&format!("\n  {} observation(s) tue(s) par `# voulu`\n", self.silenced));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "[config]\nwindow : [16:9]\n\n[figures]\n";

    fn run(figures: &str, timeline: &str) -> Review {
        let src = format!("{}{}\n[timeline]\n{}", BASE, figures, timeline);
        review(&src, None).unwrap_or_else(|e| panic!("{:?}\n{}", e, src))
    }

    fn measures(r: &Review) -> Vec<&'static str> {
        r.observations.iter().map(|o| o.measure).collect()
    }

    #[test]
    fn mots_sans_formules() {
        assert_eq!(plain_words("La pente $f'(a)$ vaut #{p(a):2} ici"), ["la", "pente", "vaut", "ici"]);
    }

    #[test]
    fn lecture_et_question() {
        let figs = "deffigure a =\n    type : circle\n    center : (50%, 50%)\n    radius : 5%\n";
        let tl = "0.000 => {\n    start : [a]\n    comment : \"Voici un cercle très joli que nous allons maintenant étudier ensemble en détail\"\n}\n\
                  2.000 => {\n    comment : \"À ton avis, que devient-il ?\"\n}\n\
                  3.000 => {\n    anim : [a move(to=(20%, 50%), 1s)]\n    comment : \"Il part à gauche.\"\n}\n";
        let r = run(figs, tl);
        let m = measures(&r);
        assert!(m.contains(&"lecture"), "{:?}", r.observations);
        assert!(m.contains(&"question"), "{:?}", r.observations);
    }

    #[test]
    fn mouvements_et_voulu() {
        let mut figs = String::new();
        for i in 0..4 {
            figs.push_str(&format!("deffigure c{} =\n    type : circle\n    center : ({}%, 50%)\n    radius : 3%\n", i, 20 + 15 * i));
        }
        let tl = "0.000 => {\n    start : [c0, c1, c2, c3]\n}\n\
                  1.000 => {\n    anim : [c0 move(up, 5%, 2s), c1 move(up, 5%, 1s), c2 move(down, 5%, 3s)]\n}\n";
        let r = run(&figs, tl);
        assert!(measures(&r).contains(&"mouvements"), "{:?}", r.observations);
        // Les mêmes, ensemble : une seule chose à suivre
        let ensemble = tl.replace("1s)", "2s)").replace("down, 5%, 3s", "up, 5%, 2s");
        assert!(!measures(&run(&figs, &ensemble)).contains(&"mouvements"));

        let tl2 = tl.replace("1.000 =>", "# voulu : trois cercles bougent\n1.000 =>");
        let r2 = run(&figs, &tl2);
        assert!(!measures(&r2).contains(&"mouvements"), "{:?}", r2.observations);
        assert_eq!(r2.silenced, 1);
        assert_eq!(r2.intended[0].reason, "trois cercles bougent");
    }

    #[test]
    fn valeurs_qui_changent() {
        let figs = "defparam a = 1\ndefparam b = 1\n\
                    deffigure ta =\n    type : text\n    content : \"a = #{a:1}\"\n    pos : (30%, 50%)\n\
                    deffigure tb =\n    type : text\n    content : \"b = #{b:1}\"\n    pos : (70%, 50%)\n";
        let tl = "0.000 => {\n    start : [ta, tb]\n}\n1.000 => {\n    anim : [a to(3, 2s), b to(5, 2s)]\n}\n";
        let r = run(figs, tl);
        let m: Vec<&Observation> = r.observations.iter().filter(|o| o.measure == "mouvements").collect();
        assert_eq!(m.len(), 1, "{:?}", r.observations);
        assert!(m[0].message.contains("changent"), "{}", m[0].message);
    }

    #[test]
    fn coefficients_lies() {
        // a et b pilotent la même courbe : une seule chose à regarder
        let figs = "defparam a = 1\ndefparam b = 0\n\
                    deffigure r =\n    type : axes\n    from : (10%, 10%)\n    to : (90%, 90%)\n    xrange : [-3, 3]\n    yrange : [-3, 3]\n\
                    deffigure p =\n    type : plot\n    axes : r\n    expr : a*x^2 + b*x - 1\n\
                    deffigure t =\n    type : text\n    content : \"a = #{a:1}\"\n    pos : (20%, 95%)\n";
        let tl = "0.000 => {\n    start : [r, p, t]\n}\n1.000 => {\n    anim : [a to(2, 2s), b to(1, 2s)]\n}\n";
        let r = run(figs, tl);
        assert!(!measures(&r).contains(&"mouvements"), "{:?}", r.observations);
    }

    #[test]
    fn grille_lue() {
        let src = format!("# grille : intuition\n{}deffigure a =\n    type : circle\n    center : (50%, 50%)\n    radius : 5%\n\n[timeline]\n0.000 => {{\n    start : [a]\n}}\n", BASE);
        assert_eq!(review(&src, None).unwrap().profile.as_deref(), Some("intuition"));
    }
}
