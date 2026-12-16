# Didact — guide pédagogique

Pour qui écrit une vidéo `.dct`, humain ou IA. [REFERENCE.md](REFERENCE.md) dit comment écrire un fichier **valide** ; ce guide dit comment écrire une vidéo qui **fait apprendre**.

La grille ci-dessous est celle d'Augustin : 21 critères observables, pondérés selon la solidité des preuves scientifiques. Elle **oriente**, elle ne dicte pas : chaque critère a un « pourquoi », et une vidéo peut s'en écarter quand le thème le justifie, à condition de savoir pourquoi (douze figures qui arrivent d'un coup gênent au milieu d'une démonstration, mais conviennent à l'ouverture d'un chapitre porté par un exemple riche).

## Méthode

1. **Choisir le profil** (tableau plus bas) selon le but de la vidéo, et l'écrire en tête du fichier : `# grille : intuition`.
2. **Écrire le scénario avant le code**, en commentaires `#` en tête du fichier : public visé et prérequis, **un** objectif (« à la fin, le spectateur sait… »), l'erreur courante à faire tomber, l'exemple, puis les scènes (ce qu'on voit, ce qu'on dit).
3. **Écrire le `.dct`** en suivant la grille, dosée par le profil.
4. `didact f.dct --check` jusqu'à « aucun problème » (fichier valide, mise en page).
5. `didact f.dct --review` : observations de rythme et de lisibilité, chacune avec le critère qu'elle éclaire. Ce ne sont **pas** des fautes : corriger ce qui gêne vraiment la compréhension ; pour un choix voulu, écrire `# voulu : raison` sur la ligne avant le bloc de timeline (ou dans le bloc, ou avant la figure), et il n'est plus signalé.
6. `--png` aux instants clés, et regarder.

## Profils

Un profil garde les 21 critères et change le dosage : les critères renforcés montent d'un cran de poids, les allégés descendent d'un cran, certains peuvent être N/A.

| Profil (`# grille :`) | But de la vidéo | Renforcés | Allégés ou N/A possibles | Repères |
|---|---|---|---|---|
| `intuition` | Comprendre l'idée sans entrer dans les détails | 11, 8, 14, 16 | 7 (N/A possible), 5 | 3 à 8 min ; peu de formules |
| `rigoureux` | Cours complet avec preuves détaillées, peu de visuel | 5, 9, 7, 13 | 11, 14, 21 (pas de musique) | Formules nombreuses, gardées à l'écran |
| `illustre` | Cours complet porté par les images, peu de détails techniques | 3, 4, 11, 20 | 7 (un cas raisonné suffit) | Une image par idée |
| `algorithme` | Montrer un algorithme qui s'exécute | 11, 5 (état courant), 8 (« quelle case ensuite ? ») | 15 | Une étape lisible à la fois |
| `exercice` | Résoudre un problème type | 7, 6, 9 | 16, 14 (annoncer l'énoncé suffit) | Énoncé visible jusqu'au bout |

## Noter

Chaque critère se note 0 à 3 : **0** absent ou violé · **1** présent mais partiel ou irrégulier · **2** bien fait, de façon constante · **3** exemplaire, systématique et au service de la compréhension (rare ; dans le doute, 2). Noter ce qu'on voit à un instant précis, pas une impression.

**N/A** si le critère ne correspond pas au but (pas d'exemple résolu dans une vidéo de vue d'ensemble) ; on retire alors son maximum du total. N/A n'excuse jamais un défaut. Un critère qui vérifie l'absence d'un défaut (digression, texte lu, décor) n'est jamais N/A : l'absence du défaut vaut 2.

| Bloc | Poids | Pourquoi | Max |
|---|---|---|---|
| Éduquer, principes solides (1 à 8) | ×3 | Confirmés par plusieurs méta-analyses | 72 |
| Éduquer, principes conditionnels (9 à 13) | ×2 | Confirmés, mais dépendent du contexte | 30 |
| Intéresser (14 à 16) | ×2 | Retiennent le spectateur assez longtemps pour apprendre | 18 |
| Plaire (17 à 21) | ×1 | Rendent la vidéo agréable, effet faible sur l'apprentissage | 15 |

Garder les trois sous-scores séparés (éduquer, intéresser, plaire), en pourcentage du maximum applicable. Ne comptent pas : le sujet lui-même, voix humaine ou synthétique (pas de différence avec les voix modernes), visage à l'écran, vues et likes.

Dans chaque critère, **Dans Didact** dit comment le faire avec le langage, et ce que `--review` mesure.

## Éduquer — principes solides (×3)

### 1. Cohérence visuelle
**Question :** chaque élément à l'écran sert-il ce qu'on explique ?
**Pourquoi :** l'attention est limitée ; ce qui bouge ou brille sans rapport avec le contenu (décor, transitions spectaculaires, effets sonores) la consomme sans rien apprendre.
**Niveaux :** 0 décor ou effets qui attirent l'œil pendant les explications · 1 écran sobre mais quelques éléments décoratifs persistants · 2 chaque élément visible a un rôle · 3 en plus, ce qui ne sert plus disparaît ou s'estompe.
**Dans Didact :** `end : [x fadeout(0.5s)]` dès qu'une figure ne sert plus. `--review` signale une figure restée longtemps après son dernier usage pendant que d'autres arrivent.

### 2. Pas de digression hors sujet
**Question :** les anecdotes, blagues ou parenthèses servent-elles l'idée expliquée ?
**Pourquoi :** une anecdote sans lien détourne l'attention, surtout chez les débutants ; une anecdote qui illustre l'idée est utile.
**Niveaux :** 0 digressions fréquentes ou longues · 1 une ou deux digressions courtes sans lien · 2 aucune digression · 3 les anecdotes présentes éclairent le concept.

### 3. Signalement
**Question :** sait-on toujours où regarder ?
**Pourquoi :** sur un écran chargé, le spectateur perd du temps à chercher l'élément dont on parle. Surligner, entourer, faire apparaître progressivement ou griser le reste guide l'œil. À éviter : les signaux qui clignotent.
**Niveaux :** 0 écran chargé sans repère · 1 guidage à l'apparition seulement, pas quand on revient sur un élément · 2 l'élément commenté est mis en évidence à chaque fois · 3 en plus, le signal est dosé et s'efface quand on passe à autre chose.
**Dans Didact :** `color(to=red, 0.5s, part="x^2")`, une figure `frame`, `opacity` pour griser le reste. `--review` signale les figures qui arrivent nombreuses d'un coup, et les changements simultanés : des figures liées qui **se déplacent** ensemble se suivent comme une seule, mais plusieurs valeurs ou courbes qui **changent** en même temps sans lien demandent chacune un regard (des coefficients qui pilotent une même courbe comptent pour un).

### 4. Contiguïté
**Question :** les annotations sont-elles sur l'objet qu'elles décrivent, au moment où la voix en parle ?
**Pourquoi :** une étiquette loin du schéma, ou une image qui arrive après l'explication, oblige à faire le lien de tête.
**Niveaux :** 0 légendes séparées, ou voix et image décalées · 1 étiquettes sur le schéma mais calculs éloignés · 2 chaque étiquette collée à son élément, apparaissant quand la voix le nomme · 3 en plus, figure et calcul reliés visuellement (même couleur, flèche, transformation de l'un en l'autre).
**Dans Didact :** positions relatives `above(f, 1%)`, `offset(vecteur, 2%)`, `center(eq, part=...)` ; `start` et `comment` dans le même bloc.

### 5. Persistance de l'information utile
**Question :** définitions, formules et hypothèses restent-elles à l'écran tant qu'on s'en sert ?
**Pourquoi :** la parole disparaît ; une hypothèse dite à 1:00 et utilisée à 3:00 doit rester visible pour libérer la mémoire.
**Niveaux :** 0 les éléments nécessaires disparaissent dès qu'ils sont dits · 1 certains restent, d'autres disparaissent trop tôt · 2 le développement en cours reste tant qu'on s'en sert, puis au moins son résultat · 3 en plus, un long développement est condensé et un passage ancien réapparaît quand on en a besoin.
**Dans Didact :** un calcul étape par étape avec `transform(to=...)` garde le résultat ; remonter une formule dans un coin avec `move` plutôt que la retirer.

### 6. Confrontation des idées fausses
**Question :** la vidéo nomme-t-elle l'erreur ou l'intuition fausse courante, puis montre-t-elle pourquoi elle est fausse ?
**Pourquoi :** un spectateur qui croit savoir écoute moins et garde son idée fausse ; montrer l'erreur puis la réfuter fait nettement plus apprendre.
**Niveaux :** 0 exposé linéaire, aucune erreur évoquée · 1 mise en garde brève sans montrer pourquoi · 2 l'erreur est formulée puis réfutée · 3 en plus, on montre pourquoi elle est tentante, puis pourquoi elle ne tient pas (contre-exemple, image, cas limite).
**Dans Didact :** montrer la mauvaise courbe ou le mauvais calcul, laisser le temps d'y croire, puis le contre-exemple qui la casse (`color(to=red)`, `transform`).

### 7. Exemple concret traité jusqu'au bout
**Question :** au moins un exemple concret est-il traité entièrement, chaque étape justifiée ?
**Pourquoi :** voir un cas résolu de bout en bout fait mieux apprendre qu'une explication théorique seule. L'exemple peut être chiffré ou un cas raisonné. N/A seulement pour une vue d'ensemble voulue.
**Niveaux :** 0 théorie seule alors qu'un exemple était possible · 1 exemple avec des étapes sautées · 2 au moins un exemple complet et justifié · 3 en plus, l'exemple révèle le cœur du concept, ou plusieurs de difficulté croissante.

### 8. Prédiction
**Question :** avant une révélation importante, le spectateur est-il invité à prédire ?
**Pourquoi :** s'engager sur une réponse, même fausse, rend attentif à la correction. Une courte question suffit ; une longue pause imposée casse le rythme.
**Niveaux :** 0 résultats donnés sans solliciter · 1 questions rhétoriques suivies aussitôt de la réponse · 2 au moins un moment clé précédé d'une vraie question · 3 plusieurs, et la réponse revient sur les prédictions probables (« si tu as pensé X… »).
**Dans Didact :** `comment : "À ton avis, que devient la courbe si k double ?"`, puis placer le bloc qui anime environ 2 s plus tard. `--review` signale une question suivie trop vite de la suite.

## Éduquer — principes conditionnels (×2)

### 9. Notions nouvelles introduites dans l'ordre
**Question :** chaque notion est-elle posée avant d'être utilisée, et pas plusieurs à la fois ?
**Pourquoi :** découvrir un mot nouveau en plein raisonnement oblige à traiter deux choses à la fois.
**Niveaux :** 0 plusieurs termes nouveaux non définis au milieu d'une démonstration · 1 un terme utilisé puis défini après coup · 2 chaque notion posée avant usage · 3 en plus, les notions arrivent une à une.

### 10. Niveau cible cohérent
**Question :** la vidéo s'adresse-t-elle au même niveau du début à la fin ?
**Pourquoi :** ce qui aide un débutant gêne un spectateur avancé, et inversement.
**Niveaux :** 0 rappels élémentaires et sauts d'étapes avancés mélangés · 1 niveau stable sauf un ou deux passages · 2 niveau de détail constant pour un public identifiable · 3 en plus, les prérequis normaux du niveau ne sont pas réexpliqués.

### 11. Processus montré en mouvement
**Question :** quand l'idée est un changement (transformation, évolution, convergence, construction), est-il montré en train de se produire ?
**Pourquoi :** une animation n'apprend guère plus qu'une image fixe, sauf quand c'est le changement lui-même qu'il faut comprendre. N/A s'il n'y a aucun processus.
**Niveaux :** 0 processus seulement décrit ou montré par son résultat, ou tout bouge sans raison · 1 quelques étapes fixes successives · 2 le processus se produit à l'écran, définitions et résultats restent fixes · 3 en plus, le mouvement révèle ce qu'une image fixe ne montrerait pas (un invariant, comment une limite est atteinte).
**Dans Didact :** `defparam` animé avec `to`, `plot` partiel (`xrange : [0, T]`), `iterate`, `transform`.

### 12. Pas de texte lu à l'écran
**Question :** évite-t-on d'afficher des phrases entières que la voix lit en même temps ?
**Pourquoi :** lire et écouter le même texte surcharge l'attention. Exception en maths : équations, termes clés et titres courts prononcés aident plutôt.
**Niveaux :** 0 la plupart des explications sont des paragraphes affichés et lus · 1 quelques énoncés complets lus mot à mot · 2 à l'écran, seulement équations, mots clés et schémas · 3 en plus, les mots affichés complètent la voix (un nom sur un objet pendant que la voix explique son rôle).
**Dans Didact :** la phrase va dans `comment` (sous-titre ou voix off), l'écran garde l'équation ou le mot clé. `--review` signale un texte qui répète le commentaire du moment.

### 13. Structure navigable
**Question :** peut-on se repérer et revenir à un passage ?
**Pourquoi :** des parties nettes permettent de mettre en pause, revoir ou sauter ce qu'on sait.
**Niveaux :** 0 un bloc continu · 1 parties perceptibles à l'écoute, sans repère visuel · 2 transitions nettes, visuelles ou orales · 3 en plus, chaque partie porte une idée qu'on peut revoir seule, avec des repères pour y sauter.
**Dans Didact :** un titre de partie, puis vider l'écran (`end` de la scène précédente). `--review` signale une partie très longue sans changement d'écran.

## Intéresser (×2)

Une vidéo de révision directe peut avoir 1 ici : annoncer clairement ce qu'on va savoir faire est déjà utile.

### 14. Accroche
**Question :** le début donne-t-il une raison précise de regarder la suite ?
**Pourquoi :** la curiosité naît d'un manque précis dans ce qu'on sait, et elle aide à retenir ce qui suit. « Aujourd'hui on va parler de… » ne crée pas ce manque.
**Niveaux :** 0 longue introduction ou début sans annonce · 1 annonce claire du sujet, sans question ni problème · 2 une question précise ou un problème concret dans les 30 premières secondes · 3 la question est surprenante et toute la vidéo y répond.

### 15. Utilité montrée tôt
**Question :** comprend-on vite à quoi sert ce qu'on va apprendre ?
**Niveaux :** 0 jamais · 1 tard ou vaguement (« c'est utile en physique ») · 2 un usage concret dans la première minute · 3 cet usage sert de fil rouge et revient, résolu, à la fin.

### 16. Arc narratif
**Question :** la vidéo suit-elle un fil problème → tension → résolution, plutôt qu'une liste ?
**Pourquoi :** on suit et retient mieux une histoire qu'une énumération.
**Niveaux :** 0 points sans lien · 1 progression logique (définition, propriété, exemple) sans problème qui la motive · 2 un problème initial guide jusqu'à sa résolution · 3 en plus, obstacles ou fausses pistes créent une vraie tension.

## Plaire (×1)

### 17. Qualité du son
**Question :** la voix est-elle claire, sans souffle, écho ni variations de volume ?
**Niveaux :** 0 voix difficile à comprendre par moments · 1 défauts audibles · 2 voix nette, volume constant · 3 qualité studio.
**Dans Didact :** surtout fixé par la voix off (`--voice`) ; garder les pistes `audio` à un volume cohérent.

### 18. Rythme
**Question :** le rythme est-il posé, sans temps mort ni précipitation ?
**Pourquoi :** le spectateur peut mettre en pause s'il en a besoin ; les temps morts diluent, la précipitation empêche de suivre.
**Niveaux :** 0 temps morts fréquents ou débit trop rapide · 1 quelques temps morts ou passages trop rapides · 2 débit régulier, sans remplissage · 3 en plus, le rythme ralentit sur les passages difficiles et laisse le temps de regarder chaque changement.
**Dans Didact :** laisser environ 0,5 à 1 s après une animation importante avant la suivante. `--review` mesure la vitesse de lecture des sous-titres, le calme après une animation et les temps morts.

### 19. Ton conversationnel
**Question :** s'adresse-t-on directement au spectateur ?
**Pourquoi :** un style conversationnel améliore compréhension et transfert ; ce qui compte est l'adresse au spectateur, pas l'absence de vocabulaire technique.
**Niveaux :** 0 ton de manuel, impersonnel · 1 mélange · 2 on parle au spectateur tout du long · 3 en plus, la vidéo anticipe ses réactions (« tu te demandes peut-être pourquoi… »).

### 20. Visuel soigné
**Question :** le visuel est-il propre, et les couleurs servent-elles le contenu ?
**Niveaux :** 0 brouillon ou peu lisible · 1 lisible mais couleurs décoratives ou changeantes · 2 propre, code couleur cohérent · 3 en plus, le code couleur porte du sens (même couleur pour un objet dans la figure et dans l'équation).
**Dans Didact :** un `defstyle` par objet mathématique, réutilisé dans la figure et dans `color(part=...)` de l'équation.

### 21. Musique
**Question :** s'il y a de la musique, est-elle douce, instrumentale, sous la voix, et discrète pendant les passages difficiles ?
**Pourquoi :** les preuves sont partagées : une musique de fond peut nuire à un contenu exigeant, une musique douce bien placée peut rendre l'écoute agréable.
**Niveaux :** 0 forte, rythmée ou avec paroles · 1 discrète mais continue, même pendant les passages denses · 2 pas de musique, ou douce et bien sous la voix · 3 elle s'efface pendant les passages denses et revient aux transitions.
**Dans Didact :** `audio fond.mp3 volume=0.2 loop`, arrêtée (`end : [audio fond.mp3]`) avant un passage dense. `--review` signale une boucle au volume élevé.
