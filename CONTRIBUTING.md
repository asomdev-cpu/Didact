# Contribuer à Didact

Merci de votre intérêt ! Didact est écrit en Rust ; la documentation est en français
(un résumé en anglais est dans [README.en.md](README.en.md)). Issues et PR en anglais sont bienvenues.

## Avant de commencer

1. Lire [Readme/REFERENCE.md](Readme/REFERENCE.md) puis [Readme/SPEC.md](Readme/SPEC.md) : le langage.
2. Lire [Readme/ARCHITECTURE.md](Readme/ARCHITECTURE.md) : le compilateur.
3. Lire [Readme/DECISIONS.md](Readme/DECISIONS.md) : ce qui a été décidé, et pourquoi. Une idée déjà rejetée y est expliquée.
4. Pour une nouvelle fonctionnalité du langage, ouvrir d'abord une issue : le langage est stable (voir ci-dessous).

## Règle de stabilité du langage

Un fichier `.dct` valide en 1.0 doit rester valide, et donner le même rendu, dans toutes les
versions 1.x. On peut **ajouter** (une propriété, un type de figure, une animation), jamais
retirer ni changer le sens de ce qui existe. Toute addition va dans la SPEC, la REFERENCE et
le journal de la SPEC (fin de DECISIONS.md).

## Compiler et vérifier

Prérequis : voir le [README](README.md#prérequis) (sous Linux : `libasound2-dev` et `pkg-config`).

```bash
cargo build
cargo test
for f in *.dct demo_audio/*.dct; do cargo run --release -- "$f" --check || echo "ÉCHEC $f"; done
```

La CI refait tout cela sur Linux, Windows et macOS, et compile le moteur WebAssembly.
Une PR doit passer la CI.

## Pull requests

- Une PR = un sujet. Décrire le changement et comment il a été vérifié.
- Ajouter des tests pour un bug corrigé ou une fonctionnalité nouvelle.
- Pour un changement visible, ajouter ou mettre à jour une démo (`demo_*.dct`).
- Ajouter une ligne dans [CHANGELOG.md](CHANGELOG.md), section « Non publié ».

## Signaler un bug

Ouvrir une issue avec le fichier `.dct` le plus court qui montre le problème, la commande
lancée, ce qui était attendu et ce qui s'est passé, et la sortie de `didact fichier.dct --check`.

## Licence

En contribuant, vous acceptez que votre contribution soit publiée sous la licence MIT du projet.
