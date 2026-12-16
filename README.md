# Didact

> Langage de description d'animations éducatives — style 3Blue1Brown, accessible à tous, embarquable partout.

**Statut :** version 0.2.0 — 2D et 3D, LaTeX, fenêtre interactive, export PNG, MP4, HTML et audio, voix de synthèse, lecteur web (WebAssembly).

---

## Qu'est-ce que Didact ?

Didact permet de créer des animations éducatives en écrivant un fichier texte simple. Pas de code Python, pas de PowerPoint, pas de compilation vers MP4.

```
[config]
window : [16:9]
languages : [FR, EN]

[figures]

deffigure mes_axes =
    type   : axes
    origin : (10%, 50%)
    xrange : [0, 10]
    yrange : [-1, 1]

deffigure courbe_sin =
    type  : plot
    expr  : sin(x)
    axes  : mes_axes
    color : red

[timeline]

0.000 => {
    start   : [mes_axes, courbe_sin]
    comment : ["Voici la fonction sinus", "Here is the sine function"]
}

5.000 => {
    anim : [courbe_sin color(to=blue, 1s)]
}
```

Le compilateur lit ce fichier et ouvre une fenêtre avec l'animation — comme matplotlib avec ses graphes.

---

## Pourquoi Didact ?

| Outil | Limite |
|---|---|
| Manim | Code Python obligatoire, pas embarquable |
| PowerPoint | Fermé, pas versionnable, pas IA-friendly |
| LaTeX Beamer | Statique, pas animé |
| Canva / Prezi | Fermé, pas open source |
| **Didact** | Texte lisible, embarquable, open source, IA-friendly |

---

## Documentation

| Document | Pour qui |
|---|---|
| [**REFERENCE.md**](Readme/REFERENCE.md) | Tous (et les IA) — tout le langage sur une page |
| [**PEDAGOGIE.md**](Readme/PEDAGOGIE.md) | Tous (et les IA) — écrire une vidéo qui fait apprendre : grille, profils, relecture `--review` |
| [**SPEC.md**](Readme/SPEC.md) | Utilisateurs — la référence complète pour écrire un fichier `.dct` |
| [**ARCHITECTURE.md**](Readme/ARCHITECTURE.md) | Développeurs — comment fonctionne le compilateur |
| [**DECISIONS.md**](Readme/DECISIONS.md) | Tous — journal de design, état d'avancement, roadmap |
| [**WEB.md**](Readme/WEB.md) | Intégrer une animation dans une page web |

---

## Installation et test

### Prérequis

| Outil | Obligatoire ? | Pour quoi |
|---|---|---|
| [Rust](https://rustup.rs) (via rustup) | oui | compiler Didact |
| ALSA (`libasound2-dev`) + `pkg-config` | oui, **sous Linux** | le son (crate `cpal`) ; sans eux la compilation échoue |
| [ffmpeg](https://ffmpeg.org) | pour `--export mp4` et `--export audio` | encodage vidéo et audio |
| Piper ou autre synthèse vocale | pour `--voice` | voir `didact-voix.txt` |
| cible `wasm32-unknown-unknown` + `wasm-bindgen-cli` | pour le web et `--export html` | voir [Readme/WEB.md](Readme/WEB.md) |

Sous Debian / Ubuntu :

```bash
sudo apt install pkg-config libasound2-dev   # obligatoire
sudo apt install ffmpeg                      # facultatif : exports MP4 et audio
```

Fedora : `sudo dnf install pkgconf-pkg-config alsa-lib-devel`. Arch : `sudo pacman -S pkgconf alsa-lib`.
Windows et macOS n'ont besoin de rien de plus que Rust (ffmpeg reste nécessaire pour les exports).

### Compiler et lancer

```bash
cargo build
cargo run -- exemple.dct          # ouvre la fenêtre
cargo run -- exemple.dct --check  # vérifie le fichier sans l'ouvrir
cargo test
```

Exports :

```bash
cargo run --release -- cours.dct --export mp4            # vidéo (nécessite ffmpeg)
cargo run --release -- cours.dct --export mp4 --lang EN  # sous-titres anglais → cours_EN.mp4
cargo run --release -- cours.dct --export html           # page autonome (nécessite web/pkg, voir Readme/WEB.md)
cargo run --release -- cours.dct --voice                 # commentaires lus par une voix de synthèse (voir didact-voix.txt)
cargo run --release -- cours.dct --export audio          # le son seul en MP3 (« podcast »)
```

Toutes les options : `cargo run -- --help`.

---

## Structure du projet

```
didact/
├── README.md            ← ce fichier
├── LICENSE              ← licence MIT
├── Readme/              ← REFERENCE, SPEC, ARCHITECTURE, DECISIONS, WEB
├── demos/              ← mini-cours narrés (voix off : didact demos/x.dct --voice, voir demos/didact-voix.txt)
├── demo_*.dct           ← essais des fonctions du langage (une par thème) ; demo_audio/ : sons
├── exemple.dct          ← exemple complet
├── didact-voix.txt      ← configuration de la voix de synthèse (--voice)
├── assets/              ← polices et paquets Typst embarqués
├── images/              ← images utilisées par les démos
├── web/                 ← lecteur web <didact-player> et scripts de compilation WASM
├── Cargo.toml
└── src/
    ├── main.rs          ← point d'entrée CLI
    ├── lib.rs           ← le moteur (aussi compilé en WebAssembly)
    ├── lexer.rs, parser.rs, ast.rs   ← lecture du fichier .dct
    ├── resolver.rs, validator.rs, check.rs   ← résolution et vérifications
    ├── model.rs         ← modèle de la scène
    ├── runtime/         ← timeline et animations
    ├── renderer/        ← dessin (2D, 3D, LaTeX via Typst, morphing…)
    ├── output/          ← fenêtre, MP4, HTML, audio, voix
    └── web.rs           ← interface JavaScript
```

Les fichiers produits par les exports (`.mp4`, `.mp3`, `.html`, `.png`) ne sont pas versionnés : on les régénère avec `didact`.

---

## Contribuer

Pour contribuer :

1. Lire `Readme/REFERENCE.md` puis `Readme/SPEC.md` (comprendre le langage)
2. Lire `Readme/ARCHITECTURE.md` (comprendre le compilateur)
3. Lire `Readme/DECISIONS.md` (voir ce qui est prioritaire)
4. Vérifier que `cargo test` passe
5. Ouvrir une issue ou une PR

---

## Licence

MIT — voir [LICENSE](LICENSE).