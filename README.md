# Tissage aux plaquettes 1.0

Conception de motifs pour cartes à 3, 4, 5 ou 6 trous, avec ou sans trou central.

## Compiler et lancer

Rust 1.88 ou plus récent (`rustup update`), puis dans ce dossier :

    cargo run --release

Le programme est ensuite dans `target/release/tissage_plaquettes(.exe)`. Il accepte un
motif en argument : `tissage_plaquettes exemples/pentagone_losanges.json`.

Tests : `cargo test --release`

## Utilisation

- Conception : aperçu au centre, passages à droite (tableau ou grille), enfilage en bas,
  couleurs et outils à gauche. Choisir une couleur et la poser dans les trous ; choisir
  AV, AR ou repos et la portée (ensemble, paquets, individuel), puis cliquer dans
  l'aperçu ou la grille. Avec « Choisir », un clic désigne seulement la ligne.
- Tissage : le programme donne chaque passage et les trous attendus en haut.
  L'avancement est conservé dans le fichier du motif.
- Fiche à imprimer : page HTML à imprimer depuis le navigateur.
- Menu Exemples : modèles intégrés, puis les motifs du dossier `exemples`. Un fichier
  `.json` ajouté à ce dossier apparaît dans le menu.
- L'onglet Aide explique les conventions (S/Z, avant/arrière, trou en haut).
