# PGTP 1.1

**Programme de Gestion de Tissage avec Plaquettes** (Tablet Weaving Management Program)

Conception de motifs pour cartes à 3, 4, 5 ou 6 trous, avec ou sans trou central.

## Télécharger

Les versions Windows et Linux sont dans les [releases](https://github.com/norberttrupiano-wq/Tissage-Plaquettes/releases).
Décompresser, garder le dossier `exemples` à côté du programme, puis lancer `PGTP.exe` ou `./pgtp`.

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
- Langue : boutons « Français » et « English » dans la barre du haut. Le choix est gardé
  entre deux lancements et s'applique aussi à l'aide et à la fiche à imprimer.

## Impression 3D

Les plaquettes et le métier pour 8 cartes sont dans [impression_3d](impression_3d/README.md).

Une idée, une question ? Bouton « Proposer une amélioration » dans la fenêtre « À propos ».

## Licence

© 2026 Norbert Trupiano. Le logiciel, les plaquettes et le métier sont sous licence
[CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/deed.fr) : vous pouvez les utiliser, les
imprimer, les modifier et les partager en citant l'auteur, sans usage commercial, et en
gardant la même licence pour vos modifications.
Texte complet : [LICENSE](LICENSE). Les bibliothèques Rust utilisées gardent leurs propres licences.

## English

Windows and Linux builds are on the [releases](https://github.com/norberttrupiano-wq/Tissage-Plaquettes/releases) page.

Pattern design for tablet (card) weaving with 3, 4, 5 or 6-hole cards, with or without a
centre hole. Build and run with Rust 1.88 or later: `cargo run --release`. Click “English”
in the top bar to switch the language; the choice is remembered. The help tab and the
printable sheet are translated too.

Printable cards and an 8-card loom are in [impression_3d](impression_3d/README.md#english).

© 2026 Norbert Trupiano. The software, the cards and the loom are licensed under
[CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/): you may use, print, modify and share
them if you credit the author, for non-commercial purposes only, and keep the same licence
for your modifications.
Full text: [LICENSE](LICENSE). The Rust libraries used keep their own licences.
