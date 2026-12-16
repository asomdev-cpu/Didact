# Journal des versions

Ce fichier liste les changements de chaque version publiée de Didact (programme et langage).
Le détail des décisions de design est dans [Readme/DECISIONS.md](Readme/DECISIONS.md).

Numérotation : `MAJEUR.MINEUR.CORRECTIF`. Un fichier `.dct` valide en 1.0 reste valide dans
toutes les versions 1.x : une version mineure ne fait qu'ajouter.

## [Non publié]

(rien pour l'instant)

## [1.0.0] — 2026-12-16

Première version stable.

- **Langage 1.0 figé** ([SPEC](Readme/SPEC.md)) : `allow : outside | overlap | [outside, overlap]` validé tel quel ; `raw.matplotlib` accepté mais pas dessiné. Aucun autre changement par rapport à la 0.2.
- **Programmes publiés** pour Linux, Windows et macOS (Apple Silicon et Intel), avec le moteur web pour `--export html`, et leurs sommes de contrôle.
- **Galerie de démos web** (GitHub Pages) : toutes les démos jouables dans le navigateur.
- **Intégration continue** : compilation et tests sur les trois systèmes, `--check` sur toutes les démos, compilation WebAssembly.
- **`subtitles : off`** dans `[config]` : les `comment` sont lus par la voix mais pas affichés (vidéos avec voix off). Seul ajout au langage depuis le gel de la SPEC 1.0 ; les fichiers existants ne changent pas.
- **Nouvelles démos narrées** dans `demos/` : douze mini-cours d'une minute avec voix off (les anciens `demo_*.dct` restent comme tests).
- **Relecture pédagogique** `didact cours.dct --review` : rythme, vitesse de lecture des sous-titres, questions sans temps de réflexion, temps morts, figures oubliées… selon un profil de vidéo (`# grille : intuition`, `rigoureux`…), avec `# voulu :` pour signaler un choix délibéré. Ne change pas le langage.
- **Guide pédagogique** [Readme/PEDAGOGIE.md](Readme/PEDAGOGIE.md) pour qui écrit une vidéo, humain ou IA.
- **Voix** : `didact-voix.txt` propose Pocket TTS (Kyutai) pour `--voice`, la voix intégrée de Didact Studio ; Piper reste donné en exemple.
- Documentation : README en anglais (`README.en.md`), guide de contribution, modèles d'issue, ce journal.
- Dépôt nettoyé : exports générés retirés, licence à la racine, prérequis système dans le README.

## [0.2.0] — 2026-11-14

2D et 3D, LaTeX (via Typst), fenêtre interactive avec rechargement à chaud, export PNG, MP4,
HTML autonome et audio, voix de synthèse (`--voice`), lecteur web `<didact-player>`
(WebAssembly), vérification `--check` (cadre, chevauchements, sortie JSON).
