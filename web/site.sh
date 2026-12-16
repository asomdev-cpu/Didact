#!/bin/sh
# Assemble la galerie de démos (web/galerie) en un site statique dans _site/, prêt pour GitHub Pages.
#   ./web/site.sh            compile le moteur web (web/build.sh) puis assemble
#   NOBUILD=1 ./web/site.sh  réutilise web/pkg déjà compilé
# Tester : python3 -m http.server 8000 --directory _site   puis http://localhost:8000/
set -e
cd "$(dirname "$0")/.."
[ -n "$NOBUILD" ] || sh web/build.sh
[ -f web/pkg/didact_bg.wasm ] || { echo "web/pkg manquant : lancer web/build.sh"; exit 1; }

rm -rf _site
mkdir -p _site/pkg _site/demos
cp web/galerie/index.html web/galerie/voir.html web/galerie/style.css web/galerie/demos.js _site/
cp web/didact.js _site/
cp web/pkg/didact.js web/pkg/didact_bg.wasm _site/pkg/

# Les démos listées dans demos.js, avec leurs fichiers (images, sons) à côté
for f in $(grep -o 'fichier: "[^"]*"' web/galerie/demos.js | cut -d'"' -f2); do
    mkdir -p "_site/demos/$(dirname "$f")"
    cp "$f" "_site/demos/$f"
    # Voix générées par `didact <démo> --voice` (dossier <nom>_voix/ à côté du .dct)
    voix="${f%.dct}_voix"
    [ -d "$voix" ] && cp -r "$voix" "_site/demos/$(dirname "$f")/"
done
cp -r images _site/demos/
echo "OK : _site/ ($(du -sh _site | cut -f1))"
