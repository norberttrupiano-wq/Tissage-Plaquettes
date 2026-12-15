// Metier pour 8 plaquettes de 6 fils (5 + ame centrale)
// Choisir "piece" puis exporter en STL. Dimensions en mm.
// X = longueur (avant -> arriere), Y = largeur, Z = haut

piece = "assemblage"; // [assemblage, flasque_avant, flasque_arriere_g, flasque_arriere_d, molette, cliquet, bague, poulie, fuseau]

/* [General] */
nb_cartes  = 8;
pas        = 20;    // ecart entre poulies
haut_axe   = 80;    // hauteur des axes au-dessus de la planche
long_planche = 1000;
larg_planche = 200;
ep_planche   = 18;
x_avant = 60;
deport = 70;       // axe arriere au-dela du pied : les poids pendent hors de la planche
x_arriere = long_planche - 50 + deport;

/* [Axes] */
d_ensouple = 25;    // tourillon bois (ensouple avant)
d_tige     = 8;     // tige filetee M8 (arriere)
jeu        = 0.6;

/* [Pieces] */
ep_flasque = 8;
r_dent = 32; r_creux = 27; nb_dents = 18;
pivot = [34, 33];   // axe du cliquet, relatif a l'ensouple
r_gorge = d_ensouple / 2;  // chaine horizontale : meme niveau avant/arriere

$fn = 64;
entre = nb_cartes * pas + 4;         // entre flasques
y_ext = entre / 2 + ep_flasque;      // face exterieure des flasques

// Imprimee a plat ; la semelle monte depuis le lit
module flasque(d) {
  haut = haut_axe + pivot[1] + 9;
  difference() {
    union() {
      linear_extrude(ep_flasque) offset(5) offset(-5)
        polygon([[-50,0],[50,0],[44,haut],[-44,haut]]);
      translate([-50, 0, 0]) cube([100, 8, ep_flasque + 26]);
      for (x = [-50, -3, 44]) translate([x, 8, ep_flasque])
        rotate([90, 0, 90]) linear_extrude(6) polygon([[-1,-1],[20,-1],[-1,20]]);
    }
    translate([0, haut_axe, -1]) cylinder(d = d + jeu, h = ep_flasque + 2);
    for (s = [-1, 1]) {
      translate([s * pivot[0], haut_axe + pivot[1], -1]) cylinder(d = 5.3, h = 20);
      translate([s * 24, -1, ep_flasque + 15]) rotate([-90, 0, 0]) {
        cylinder(d = 4.5, h = 20);
        translate([0, 0, 5.5]) cylinder(d1 = 4.5, d2 = 9.5, h = 3.6);
      }
    }
  }
}

// Potence arriere : pied affleurant le bout de la planche, axe en porte-a-faux
module flasque_arriere() difference() {
  union() {
    linear_extrude(ep_flasque) offset(5) offset(-5)
      polygon([[-50,0],[50,0],[50,30],[deport+15,haut_axe-15],[deport+15,haut_axe+15],[20,haut_axe+15],[-50,30]]);
    translate([-50, 0, 0]) cube([100, 8, ep_flasque + 26]);
    for (x = [-50, -3, 44]) translate([x, 8, ep_flasque])
      rotate([90, 0, 90]) linear_extrude(6) polygon([[-1,-1],[20,-1],[-1,20]]);
  }
  translate([deport, haut_axe, -1]) cylinder(d = d_tige + jeu, h = ep_flasque + 2);
  for (s = [-1, 1]) translate([s * 24, -1, ep_flasque + 15]) rotate([-90, 0, 0]) {
    cylinder(d = 4.5, h = 20);
    translate([0, 0, 5.5]) cylinder(d1 = 4.5, d2 = 9.5, h = 3.6);
  }
}

module potences() for (s = [0, 1]) mirror([0, s, 0])
  translate([0, -y_ext, 0]) multmatrix([[1,0,0,0],[0,0,1,0],[0,1,0,0],[0,0,0,1]]) flasque_arriere();

module profil_rochet() {
  polygon([for (i = [0:nb_dents-1], k = [0, 1])
    let (a = 90 + i * 360 / nb_dents + (k == 1 ? 360 / nb_dents : 0), r = k == 0 ? r_dent : r_creux)
    [r * cos(a), r * sin(a)]]);
}

module molette() difference() {
  union() {
    linear_extrude(8) profil_rochet();
    linear_extrude(30) difference() {
      circle(r = 26);
      for (a = [0:60:300]) rotate(a) translate([30, 0]) circle(r = 9);
    }
  }
  translate([0, 0, -1]) cylinder(d = d_ensouple + 0.4, h = 40);
  translate([0, 0, 20]) rotate([0, 90, 30]) cylinder(d = 3.5, h = 40);
}

module cliquet() linear_extrude(7.5) difference() {
  union() {
    polygon([[0.3,27.6],[11.5,31.2],[34,27],[34,39],[6,37],[0.3,33]]);
    translate(pivot) circle(r = 6);
  }
  translate(pivot) circle(d = 5.4);
}

module bague() difference() {
  cylinder(d = d_ensouple + 13, h = 12);
  translate([0, 0, -1]) cylinder(d = d_ensouple + 0.4, h = 20);
  translate([0, 0, 6]) rotate([0, 90, 0]) cylinder(d = 3.5, h = 40);
}

module poulie() rotate_extrude() {
  l = pas - 0.4; b = d_tige / 2 + 0.35;
  polygon([[b,0],[17,0],[17,1.5],[r_gorge,6],[r_gorge,l-6],[17,l-1.5],[17,l],[b,l]]);
}

// Reserve de chaine : on enroule au milieu, on bloque dans la fente
module fuseau() linear_extrude(5) difference() {
  offset(1.5) offset(-1.5) union() {
    translate([0, -7]) square([16, 14]);
    translate([10, -4]) square([50, 8]);
    translate([54, -7]) square([16, 14]);
  }
  translate([-1, -0.9]) square([9, 1.8]);      // fente de blocage, cote cartes
  translate([8, 0]) circle(d = 3);
  translate([63, 0]) circle(d = 4.5);          // emerillon, cote poids
}

module carte() translate([0, 0, -2]) difference() {
  cylinder(r = 49, h = 4, $fn = 5);
  for (i = [0:4]) rotate(i * 72) translate([39, 0, -1]) cylinder(d = 5, h = 6);
  translate([0, 0, -1]) cylinder(d = 5, h = 6);
}

module fil(a, b, d = 0.9) hull() {
  translate(a) sphere(d = d, $fn = 8); translate(b) sphere(d = d, $fn = 8);
}

module mecanisme_avant() translate([x_avant, 0, haut_axe]) {
  color("tan") translate([0, -y_ext - 31, 0]) rotate([-90, 0, 0])
    cylinder(d = d_ensouple, h = 2 * y_ext + 44);
  color("orange") translate([0, -y_ext - 1, 0]) rotate([90, 0, 0]) molette();
  color("crimson") translate([0, -y_ext - 1.2, 0]) rotate([90, 0, 0]) cliquet();
  color("orange") translate([0, y_ext + 1, 0]) rotate([-90, 0, 0]) bague();
}

module flasques(d) for (s = [0, 1]) rotate(s * 180)
  translate([0, -y_ext, 0]) multmatrix([[1,0,0,0],[0,0,1,0],[0,1,0,0],[0,0,0,1]]) flasque(d);

module assemblage() {
  zc = haut_axe + r_gorge; x_pied = 200; x_carte = 300;
  color("burlywood") translate([0, -larg_planche/2, -ep_planche])
    cube([long_planche, larg_planche, ep_planche]);
  color("steelblue") translate([x_avant, 0, 0]) flasques(d_ensouple);
  color("steelblue") translate([x_arriere - deport, 0, 0]) potences();
  mecanisme_avant();
  color("silver") translate([x_arriere, -100, haut_axe]) rotate([-90,0,0]) cylinder(d = d_tige, h = 200);
  color("ivory") translate([x_avant, -10, zc]) cube([x_pied - x_avant, 20, 1]);
  for (i = [0:nb_cartes-1]) {
    k = i - (nb_cartes - 1) / 2;
    yc = k * 4.4; yp = k * pas;
    xf = (i % 2 == 0) ? 850 : 760;
    yf = yc + (yp - yc) * (xf - x_carte) / (x_arriere - x_carte);
    color("orange") translate([x_arriere, yp - (pas - 0.4)/2, haut_axe]) rotate([-90,0,0]) poulie();
    color(i % 2 ? "gold" : "khaki") translate([x_carte, yc, zc]) rotate([90, 0, 0]) rotate(90) carte();
    for (j = [0:5]) {
      p = j == 5 ? [x_carte, yc, zc]
        : [x_carte + 39*cos(90 + 72*j), yc, zc + 39*sin(90 + 72*j)];
      color(j == 5 ? "black" : ["red","navy","green","white","purple"][j]) {
        fil([x_pied, k * 2.4, zc], p); fil(p, [xf, yf, zc]);
      }
    }
    color("limegreen") translate([xf, yf, zc - 2.5]) rotate(atan((yp-yc)/(x_arriere-x_carte))) fuseau();
    color("dimgray") {
      fil([xf + 66, yf + (yp-yc)*66/(x_arriere-x_carte), zc], [x_arriere, yp, zc], 1.2);
      zb = i % 2 ? -110 : -190;
      fil([x_arriere + r_gorge, yp, haut_axe], [x_arriere + r_gorge, yp, zb + 45], 1.2);
      translate([x_arriere + r_gorge, yp, zb]) cylinder(d = 18, h = 45);
    }
  }
}

if (piece == "flasque_avant") flasque(d_ensouple);
else if (piece == "flasque_arriere_d") flasque_arriere();
else if (piece == "flasque_arriere_g") mirror([1,0,0]) flasque_arriere();
else if (piece == "molette") molette();
else if (piece == "cliquet") cliquet();
else if (piece == "bague") bague();
else if (piece == "poulie") poulie();
else if (piece == "fuseau") fuseau();
else assemblage();
