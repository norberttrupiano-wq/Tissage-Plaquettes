# PGTP – Programme de Gestion de Tissage avec Plaquettes

Application Rust (eframe/egui 0.33) de conception de motifs pour le tissage aux
plaquettes. Interface bilingue français/anglais ; commentaires et noms en français.

## Structure
- `src/modele.rs` : motif, simulation, exemples. Aucune dépendance à l'interface.
- `src/rendu.rs` : géométrie des fils (hélices), commune à l'écran et au SVG.
- `src/fiche.rs` : fiche HTML imprimable.
- `src/main.rs` : interface.
- `src/langue.rs` : français/anglais. Tout texte affiché passe par `lg.t("fr", "en")` ou
  `tr!(lg, "fr {}", "en {}", …)`. Français par défaut.

## Conventions à ne pas casser (couvertes par les tests)
- Cartes vues de la droite du tisserand ; angle 90° en haut, 0° côté opposé au tisserand.
  Trous numérotés en sens trigonométrique, comme sur la tranche des plaquettes imprimées.
- « Avant » : le haut s'éloigne du tisserand, l'angle diminue.
- État d'une carte en demi-pas (180° / nombre de trous). Un pas = 2.
- Un demi-pas concerne toutes les cartes : même parité partout, sinon pas de foule commune.
- S : carte penchée « \ » vue de dessus ; S + avant donne des fils penchés « \ ».
- Le fil d'âme est à la hauteur 0 et ne tourne pas.
- Format de fichier : JSON, `version` 1. Incrémenter si la structure change.

## Matériel associé
Fichiers STL et OpenSCAD dans `impression_3d/`, copiés de `D:\tissages\plaquettes` et `D:\tissages\metier`.
Métier pour 8 cartes (poids et émerillon par carte), plaquettes OpenSCAD de 4 mm.
Rayons des trous : 36, 38, 39, 42 mm pour 3, 4, 5, 6 trous.

## Commandes
`cargo run --release`, `cargo test --release`.
`TISSAGE_SORTIE=dossier cargo test` conserve des fiches et motifs d'essai.

## Publier une version
Changer `version` dans `Cargo.toml` (et « PGTP X.Y » dans `src/langue.rs`, `src/main.rs`, `README.md`, et les nouveautés dans `release.yml`), puis pousser sur `main` :
`.github/workflows/release.yml` teste, compile Windows et Linux et crée la release `vX.Y.Z`.

## Limites connues
- Aperçu : recouvrement des points isolés par les longs flottés = approximation.
- Non testé ici : Windows, et les boîtes de dialogue de fichiers.
