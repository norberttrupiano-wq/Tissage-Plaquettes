# Impression 3D / 3D printing

[Français](#français) · [English](#english)

## Français

Tout s'imprime à plat, sans support. Dimensions en mm. Les fichiers `.stl` sont prêts à
imprimer ; les fichiers `.scad` sont les sources, à modifier avec [OpenSCAD](https://openscad.org).

Budget à prévoir : [Estimation coût matière](Estimation_cout_matiere.md#français).

### Plaquettes (`plaquettes/`)

Cartes à 3, 4, 5 ou 6 trous avec un trou central, numérotées sur la tranche par des
**chiffres** ou par des **points** : choisir l'un ou l'autre, une plaquette par carte.

| Trous | Encombrement | Rayon des trous (réglage dans PGTP) |
|---|---|---|
| 3 | 71 × 82 × 4 | 36 |
| 4 | 91 × 91 × 4 | 38 |
| 5 | 88 × 92 × 4 | 39 |
| 6 | 99 × 92 × 4 | 42 |

### Métier pour 8 cartes (`metier/`)

Prévu pour 8 cartes à 5 trous et fil d'âme, soit 48 fils de chaîne. La plus grande pièce
mesure 135 × 95 × 34.

À imprimer :

- 8 plaquettes à 5 trous
- 2 `flasque_avant`, 1 `flasque_arriere_g`, 1 `flasque_arriere_d` (4 parois, 30 % de remplissage minimum)
- 1 `molette` (dents vers le plateau), 1 `cliquet`, 1 `bague`
- 8 `poulie`, 8 `fuseau`

À fournir :

- planche 1000 × 200 × 18 ; 8 vis à bois 4 × 25 à tête fraisée
- tourillon en bois, diamètre 25, longueur 224 (ensouple)
- tige filetée M8 × 200 et 4 écrous (ou 2 écrous freins)
- vis M5 × 25, écrou frein et rondelles (axe du cliquet)
- 2 vis 3 × 16 (molette et bague) ; 2 petits pitons (ensouple)
- baguette diamètre 5-6, longueur 80 (accroche de la chaîne)
- 8 émerillons de pêche ; 8 poids de 200 à 250 g, diamètre 28 maximum
- 8 petits élastiques (fils d'âme) ; 2 serre-joints

Montage :

1. Flasques avant : axe à 60 mm du bout, pieds vers l'intérieur.
2. Potences arrière : pied affleurant le bout, axe au-delà de la planche.
3. Ensouple : molette côté cliquet, bague de l'autre côté, puis visser.
4. Serrer la planche au bord de la table, poids dans le vide.

Ourdissage, pour chaque carte :

1. 5 fils dans les trous 1 à 5, 1 fil dans le trou central.
2. Nouer les 6 fils sur la baguette avant et la relier aux pitons de l'ensouple par deux
   cordons. La bande s'enroule par le dessus.
3. Enrouler la réserve sur le fuseau et bloquer les fils dans la fente.
4. Relier le fil d'âme au fuseau par un petit élastique.
5. Fuseau, émerillon, cordon, poulie, poids. Décaler les fuseaux d'environ 9 cm, une carte sur deux.

### Licence

© 2026 Norbert Trupiano. Le logiciel, les plaquettes et le métier sont sous licence
[CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/deed.fr) : vous pouvez les utiliser, les
imprimer, les modifier et les partager en citant l'auteur, sans usage commercial, et en
gardant la même licence pour vos modifications.
Texte complet : [LICENSE](../LICENSE).

## English

Everything prints flat, without supports. Dimensions in mm. The `.stl` files are ready to
print; the `.scad` files are the sources, editable with [OpenSCAD](https://openscad.org).

Budget: [Material cost estimate](Estimation_cout_matiere.md#english).

### Weaving cards (`plaquettes/`)

Cards with 3, 4, 5 or 6 holes (`trous`) plus a centre hole, numbered on the edge with
**digits** (`chiffres`) or **dots** (`points`): pick one style, one print per card.

| Holes | Size | Hole radius (setting in PGTP) |
|---|---|---|
| 3 | 71 × 82 × 4 | 36 |
| 4 | 91 × 91 × 4 | 38 |
| 5 | 88 × 92 × 4 | 39 |
| 6 | 99 × 92 × 4 | 42 |

### Loom for 8 cards (`metier/`)

Designed for 8 five-hole cards with a core thread, i.e. 48 warp threads. The largest part
measures 135 × 95 × 34.

To print:

- 8 five-hole cards
- 2 `flasque_avant` (front brackets), 1 `flasque_arriere_g` and 1 `flasque_arriere_d` (left and right rear brackets); 4 walls, 30% infill minimum
- 1 `molette` (ratchet knob, teeth towards the bed), 1 `cliquet` (pawl), 1 `bague` (collar)
- 8 `poulie` (pulleys), 8 `fuseau` (warp bobbins)

To supply:

- board 1000 × 200 × 18; 8 countersunk wood screws 4 × 25
- wooden dowel, diameter 25, length 224 (cloth beam)
- M8 × 200 threaded rod and 4 nuts (or 2 lock nuts)
- M5 × 25 screw, lock nut and washers (pawl axle)
- 2 screws 3 × 16 (knob and collar); 2 small screw eyes (beam)
- rod, diameter 5-6, length 80 (to tie the warp)
- 8 fishing swivels; 8 weights of 200 to 250 g, diameter 28 maximum
- 8 small elastic bands (core threads); 2 clamps

Assembly:

1. Front brackets: axle 60 mm from the end, feet facing inwards.
2. Rear brackets: foot flush with the end, axle beyond the board.
3. Beam: knob on the pawl side, collar on the other side, then screw them on.
4. Clamp the board at the edge of the table, weights hanging free.

Warping, for each card:

1. 5 threads in holes 1 to 5, 1 thread in the centre hole.
2. Tie the 6 threads to the front rod and link it to the screw eyes of the beam with two
   cords. The band winds over the top.
3. Wind the spare warp on the bobbin and lock the threads in the slot.
4. Link the core thread to the bobbin with a small elastic band.
5. Bobbin, swivel, cord, pulley, weight. Offset the bobbins by about 9 cm on every other card.

### Licence

© 2026 Norbert Trupiano. The software, the cards and the loom are licensed under
[CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/): you may use, print, modify and share
them if you credit the author, for non-commercial purposes only, and keep the same licence
for your modifications.
Full text: [LICENSE](../LICENSE).
