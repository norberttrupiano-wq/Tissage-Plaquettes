// Plaquette de tissage a 3, 4, 5 ou 6 trous, numerotes sur la tranche
// Dimensions en mm. Imprimer a plat, sans support.

/* [Plaquette] */
nb_trous     = 5;    // [3, 4, 5, 6]
trou_central = true; // passage du fil d'ame
epaisseur    = 4;
diam_trou    = 5;
chanfrein    = 0.8;  // adoucit les bords des trous
// rayon du cercle des trous : 0 = valeur conseillee selon la forme
rayon_force  = 0;

/* [Gravure] */
marquage     = "chiffres"; // [chiffres, points]
profondeur   = 0.6;
haut_chiffre = 3;    // doit rester inferieur a l'epaisseur
police       = "DejaVu Sans:style=Bold";

$fn = 48;
n = nb_trous;
demi = 180 / n;
rayon_trous = rayon_force > 0 ? rayon_force : [36, 38, 39, 42][n - 3];
r_cote   = rayon_trous * cos(demi) + 9.74;      // distance centre -> cote
R        = r_cote / cos(demi);                  // rayon aux sommets
r_meplat = rayon_trous + 7.7;                   // distance centre -> coin coupe

assert(haut_chiffre < epaisseur, "Chiffre plus haut que la tranche");
assert(r_meplat - profondeur - rayon_trous - diam_trou/2 - chanfrein > 2,
       "Paroi trop mince entre trou et gravure");

module contour() {
  offset(1) offset(-1)
  intersection() {
    circle(r = R, $fn = n);
    rotate(demi) circle(r = r_meplat / cos(demi), $fn = n);
  }
}

module trou() {
  translate([0, 0, -1]) cylinder(d = diam_trou, h = epaisseur + 2);
  translate([0, 0, -0.01])
    cylinder(d1 = diam_trou + 2*chanfrein, d2 = diam_trou, h = chanfrein);
  translate([0, 0, epaisseur - chanfrein + 0.01])
    cylinder(d1 = diam_trou, d2 = diam_trou + 2*chanfrein, h = chanfrein);
}

module marque(n) {
  translate([r_meplat - profondeur, 0, epaisseur / 2])
    rotate([90, 0, 90]) linear_extrude(profondeur + 1)
      if (marquage == "points")
        for (k = [0:n-1]) translate([(k - (n-1)/2) * 2, 0]) circle(d = 1.2);
      else
        text(str(n), size = haut_chiffre, font = police,
             halign = "center", valign = "center");
}

difference() {
  linear_extrude(epaisseur) contour();
  if (trou_central) trou();
  for (i = [0:n-1]) rotate(i * 360 / n) {
    translate([rayon_trous, 0, 0]) trou();
    marque(i + 1);
  }
}
