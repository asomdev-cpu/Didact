// Liste des démos de la galerie (web/galerie). `fichier` : chemin depuis la racine du dépôt.
// Pour ajouter une démo : une ligne ici, puis relancer web/site.sh (ou pousser sur main).
export const SECTIONS = [
  { titre: "Mini-cours", demos: [
    { id: "taylor_sinus", fichier: "taylor_sinus.dct", titre: "Approcher sin(x) par Taylor",
      texte: "Une mini-leçon de 40 secondes : les polynômes de Taylor rattrapent le sinus, ordre après ordre." },
    { id: "demo-TDlambdalearning", fichier: "demo-TDlambdalearning.dct", titre: "TD(λ)-learning",
      texte: "Évaluer une politique pas à pas : traces d'éligibilité et mises à jour (cours LINMA2222, ~5 min)." },
    { id: "demo-Qlambdalearning", fichier: "demo-Qlambdalearning.dct", titre: "Q(λ)-learning de Watkins",
      texte: "Apprendre Q* en explorant (cours LINMA2222, ~6 min)." },
  ]},
  { titre: "Tour d'horizon", demos: [
    { id: "demo_complete", fichier: "demo_complete.dct", titre: "Tout Didact en 80 secondes",
      texte: "Formes, animations, groupes, références dynamiques, graphes, LaTeX." },
    { id: "demo_langage", fichier: "demo_langage.dct", titre: "Groupes et animations",
      texte: "defgroup, draw, write, slidein / slideout : le style « 3Blue1Brown »." },
    { id: "exemple", fichier: "exemple.dct", titre: "Un premier exemple",
      texte: "Un rectangle qui suit une sinusoïde, une étoile et un angle θ." },
  ]},
  { titre: "Formes, texte et mathématiques", demos: [
    { id: "demo_formes", fichier: "demo_formes.dct", titre: "Toutes les formes",
      texte: "Chaque forme dessinable du langage." },
    { id: "demo_details", fichier: "demo_details.dct", titre: "Détails",
      texte: "Graduations en π, coins arrondis, étoiles, marqueurs, images SVG importées." },
    { id: "demo_latex", fichier: "demo_latex.dct", titre: "LaTeX",
      texte: "Des formules LaTeX complètes, composées dans le navigateur." },
    { id: "demo_equations", fichier: "demo_equations.dct", titre: "Équations terme à terme",
      texte: "transform et color(part=…) pour faire vivre une équation." },
    { id: "demo_graphes", fichier: "demo_graphes.dct", titre: "Repères et graphes",
      texte: "Texte, maths, axes et courbes." },
    { id: "demo_analyse", fichier: "demo_analyse.dct", titre: "Analyse",
      texte: "deffunction, sommes de Riemann, tangentes, aires sous la courbe." },
  ]},
  { titre: "Animer", demos: [
    { id: "demo_animations", fichier: "demo_animations.dct", titre: "Références dynamiques",
      texte: "Un angle θ qui suit un point en mouvement." },
    { id: "demo_parametres", fichier: "demo_parametres.dct", titre: "Paramètres animés",
      texte: "defparam et to(…) : tout peut dépendre d'un paramètre." },
    { id: "demo_modeles", fichier: "demo_modeles.dct", titre: "Modèles et répétitions",
      texte: "defmodel et defrepeat : 8 rectangles de Riemann, puis 16." },
    { id: "demo_transformations", fichier: "demo_transformations.dct", titre: "Transformations",
      texte: "Expressions riches et transformations du plan et de l'espace." },
  ]},
  { titre: "Champs, flots et hasard", demos: [
    { id: "demo_niveaux", fichier: "demo_niveaux.dct", titre: "Caméra et courbes de niveau",
      texte: "Zoom de la caméra 2D, régions, lignes de niveau." },
    { id: "demo_champs_2d", fichier: "demo_champs_2d.dct", titre: "Champs de vecteurs",
      texte: "Champ 2D, récurrence libre, optimiseur sur une courbe." },
    { id: "demo_flots_hasard_graphes", fichier: "demo_flots_hasard_graphes.dct", titre: "Flots, hasard et graphes",
      texte: "Équations différentielles, tirages aléatoires, graphes, couleur par pixel." },
  ]},
  { titre: "3D", demos: [
    { id: "demo_3d_galerie", fichier: "demo_3d_galerie.dct", titre: "Galerie 3D",
      texte: "Surface paramétrée, palettes, courbe, sphère, champ." },
    { id: "demo_3d_optimiseurs", fichier: "demo_3d_optimiseurs.dct", titre: "Trois optimiseurs",
      texte: "Descente de gradient, momentum et Adam dans une vallée étroite." },
    { id: "demo_3d_tenseur", fichier: "demo_3d_tenseur.dct", titre: "Tenseur des contraintes",
      texte: "Un élément de matière et ses contraintes, qui tourne." },
  ]},
  { titre: "Son", demos: [
    { id: "demo_audio", fichier: "demo_audio/demo_audio.dct", titre: "Son",
      texte: "Une note de fond et un « bip » à chaque apparition (cliquer sur ▶ pour entendre)." },
  ]},
];

export const DEMOS = SECTIONS.flatMap((s) => s.demos);
