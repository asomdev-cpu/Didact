// Liste des démos de la galerie (web/galerie). `fichier` : chemin depuis la racine du dépôt.
// Pour ajouter une démo : une ligne ici, puis relancer web/site.sh (ou pousser sur main).
export const SECTIONS = [
  { titre: "Géométrie et analyse", demos: [
    { id: "pythagore", fichier: "demos/pythagore.dct", vignette: 62, titre: "Pythagore sans calcul",
      texte: "Quatre triangles qu'on fait glisser suffisent à prouver a² + b² = c² (1 min, voix off)." },
    { id: "cercle_trigo", fichier: "demos/cercle_trigo.dct", vignette: 64, titre: "Sinus et cosinus, nés d'un cercle",
      texte: "Un point qui tourne, et sa hauteur qui dessine la vague du sinus (1 min, voix off)." },
    { id: "derivee", fichier: "demos/derivee.dct", vignette: 62, titre: "La dérivée",
      texte: "De la sécante à la tangente : la pente en un point, comme une limite (1 min, voix off)." },
    { id: "integrale", fichier: "demos/integrale.dct", vignette: 45, titre: "L'intégrale",
      texte: "Coincer une aire courbe entre deux sommes de rectangles (1 min, voix off)." },
    { id: "taylor", fichier: "demos/taylor.dct", vignette: 40, titre: "Comment la calculatrice calcule sin(x)",
      texte: "Les séries de Taylor, en français ou en anglais, avec sous-titres (1 min, voix off)." },
  ]},
  { titre: "Algèbre, hasard, dynamique", demos: [
    { id: "matrices", fichier: "demos/matrices.dct", vignette: 41, titre: "Les matrices",
      texte: "Une matrice, ce sont les nouvelles places de deux flèches : cisaillement, rotation, aplatissement (1 min, voix off)." },
    { id: "courbe_en_cloche", fichier: "demos/courbe_en_cloche.dct", vignette: 66, titre: "La courbe en cloche",
      texte: "Moyenner des tirages au hasard fait apparaître la loi normale : le théorème central limite (1 min, voix off)." },
    { id: "pendule", fichier: "demos/pendule.dct", vignette: 57, titre: "Le pendule et l'espace des phases",
      texte: "Tout l'avenir d'un pendule dans une seule image (1 min, voix off)." },
    { id: "mandelbrot", fichier: "demos/mandelbrot.dct", vignette: 68, titre: "L'ensemble de Mandelbrot",
      texte: "z → z² + c, puis un zoom sans fin dans la fractale (1 min, voix off)." },
  ]},
  { titre: "Informatique et IA", demos: [
    { id: "tri_bulles", fichier: "demos/tri_bulles.dct", vignette: 44, titre: "Le tri à bulles",
      texte: "Ranger cinq nombres en comparant des voisins, et compter le coût (1 min, voix off)." },
    { id: "dijkstra", fichier: "demos/dijkstra.dct", vignette: 85, titre: "Le plus court chemin",
      texte: "L'algorithme de Dijkstra pas à pas, comme dans un GPS (1 min 30, voix off)." },
    { id: "descente_gradient", fichier: "demos/descente_gradient.dct", vignette: 60, titre: "La descente de gradient",
      texte: "Comment une IA apprend : descendre une vallée dans le brouillard, en 3D (1 min, voix off)." },
  ]},
  { titre: "Cours complets (LINMA2222)", demos: [
    { id: "demo-TDlambdalearning", fichier: "demo-TDlambdalearning.dct", titre: "TD(λ)-learning",
      texte: "Évaluer une politique pas à pas : traces d'éligibilité et mises à jour (~5 min)." },
    { id: "demo-Qlambdalearning", fichier: "demo-Qlambdalearning.dct", titre: "Q(λ)-learning de Watkins",
      texte: "Apprendre Q* en explorant (~6 min)." },
  ]},
];

export const DEMOS = SECTIONS.flatMap((s) => s.demos);
