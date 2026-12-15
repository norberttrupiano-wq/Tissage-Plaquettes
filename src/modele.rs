//! Modèle du tissage : indépendant de l'interface, entièrement testable.
//!
//! Conventions
//! - On regarde une carte depuis la droite du tisserand : l'avant (tisserand) est à gauche.
//! - Angle d'un trou : 90° = en haut, 0° = côté opposé au tisserand.
//! - Rotation « avant » : le haut de la carte s'éloigne du tisserand (l'angle diminue).
//! - L'unité d'angle est le demi-pas : 180° / nombre de trous.
//! - Enfilage S : vue de dessus, la carte penche comme « \ ». Z : comme « / ».

use crate::{langue::Langue, tr};
use serde::{Deserialize, Serialize};

pub const MAX_TROUS: usize = 6;
pub const MAX_CARTES: usize = 60;
pub const MAX_RANGS: usize = 400;
pub const MAX_PAQUETS: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Enfilage {
    S,
    Z,
}

/// Choix du passage de la trame quand plusieurs ouvertures existent.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Foule {
    Auto,
    Basse,
    Haute,
    Alternee,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Carte {
    pub enfilage: Enfilage,
    /// Trou placé en haut au départ (0 = trou n° 1).
    pub depart: usize,
    pub paquet: u8,
    /// Couleur (indice de palette) de chaque trou ; None = trou vide.
    pub fils: Vec<Option<usize>>,
    pub ame: Option<usize>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Rang {
    /// Demi-pas : concerne forcément toutes les cartes.
    pub demi: bool,
    /// +1 avant, -1 arrière, 0 repos.
    pub rot: Vec<i8>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Motif {
    pub nom: String,
    pub nb_trous: usize,
    pub ame: bool,
    /// Départ carte sur la pointe (sinon posée sur un côté).
    pub pointe: bool,
    pub foule: Foule,
    pub rayon_mm: f32,
    pub palette: Vec<[u8; 3]>,
    pub trame: [u8; 3],
    pub cartes: Vec<Carte>,
    pub rangs: Vec<Rang>,
    pub repetitions: usize,
    pub limite_flotte: usize,
    pub limite_torsion: f32,
}

#[derive(Serialize, Deserialize)]
pub struct Fichier {
    pub format: String,
    pub version: u32,
    pub motif: Motif,
    /// Nombre de passages déjà tissés.
    pub passage: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ouverture {
    pub seuil: f32,
    /// Hauteur libre, en fraction du rayon des trous.
    pub ecart: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Flotte {
    pub carte: usize,
    pub trou: usize,
    pub debut: usize,
    pub longueur: usize,
    pub dessus: bool,
}

/// Résultat du calcul pour toutes les répétitions.
#[derive(Default)]
pub struct Simulation {
    /// etats[p][c] : position de la carte c après p passages, en demi-pas.
    pub etats: Vec<Vec<i32>>,
    pub foules: Vec<Ouverture>,
    pub flottes: Vec<Flotte>,
    pub flotte_max: usize,
    /// Torsion par carte, en tours : (nette à la fin, maximale atteinte).
    pub torsion: Vec<(f32, f32)>,
    /// Le fil d'âme change-t-il de côté au moins une fois ?
    pub ame_liee: bool,
}

pub fn rayon_conseille(n: usize) -> f32 {
    [36.0, 38.0, 39.0, 42.0][n.clamp(3, 6) - 3]
}

pub fn nom_forme(n: usize, lg: Langue) -> &'static str {
    match n { ..=3 => "Triangle", 4 => lg.t("Carré", "Square"), 5 => lg.t("Pentagone", "Pentagon"), _ => lg.t("Hexagone", "Hexagon") }
}

/// Cartes tournant dans le sens `v`, regroupées : « 1-2, 6-9 ». « toutes » si aucune ne manque.
pub fn plages(rot: &[i8], v: i8, lg: Langue) -> String {
    if !rot.is_empty() && rot.iter().all(|x| *x == v) {
        return lg.t("toutes", "all").into();
    }
    let mut groupes: Vec<(usize, usize)> = vec![];
    for c in (0..rot.len()).filter(|&c| rot[c] == v).map(|c| c + 1) {
        match groupes.last_mut() {
            Some(g) if g.1 + 1 == c => g.1 = c,
            _ => groupes.push((c, c)),
        }
    }
    let textes: Vec<String> = groupes
        .iter()
        .map(|&(a, b)| if a == b { a.to_string() } else { format!("{a}-{b}") })
        .collect();
    textes.join(", ")
}

impl Motif {
    pub fn nouveau(n: usize, nb_cartes: usize) -> Self {
        let n = n.clamp(3, MAX_TROUS);
        let cartes = (0..nb_cartes).map(|_| Self::carte_neuve()).collect();
        Motif {
            nom: "Sans titre".into(),
            nb_trous: n,
            ame: false,
            pointe: false,
            foule: Foule::Auto,
            rayon_mm: rayon_conseille(n),
            palette: vec![
                [168, 38, 45],
                [238, 222, 190],
                [32, 62, 104],
                [214, 158, 46],
                [58, 110, 72],
                [50, 42, 40],
            ],
            trame: [120, 30, 36],
            cartes,
            rangs: (0..4 * n).map(|_| Rang { demi: false, rot: vec![1; nb_cartes] }).collect(),
            repetitions: 2,
            limite_flotte: 4,
            limite_torsion: 10.0,
        }
    }

    pub fn carte_neuve() -> Carte {
        Carte {
            enfilage: Enfilage::S,
            depart: 0,
            paquet: 0,
            fils: (0..MAX_TROUS).map(|k| Some(k % 2)).collect(),
            ame: Some(1),
        }
    }

    /// Remet le motif dans un état cohérent (après édition ou lecture d'un fichier).
    pub fn normaliser(&mut self) {
        self.nb_trous = self.nb_trous.clamp(3, MAX_TROUS);
        if self.palette.is_empty() {
            self.palette.push([200, 200, 200]);
        }
        let np = self.palette.len();
        self.cartes.truncate(MAX_CARTES);
        if self.cartes.is_empty() {
            self.cartes.push(Self::carte_neuve());
        }
        for c in &mut self.cartes {
            c.fils.resize(MAX_TROUS, Some(0));
            for f in c.fils.iter_mut().chain(std::iter::once(&mut c.ame)) {
                if f.is_some_and(|i| i >= np) {
                    *f = Some(0);
                }
            }
            c.depart %= self.nb_trous;
            c.paquet = c.paquet.min(MAX_PAQUETS - 1);
        }
        let nc = self.cartes.len();
        self.rangs.truncate(MAX_RANGS);
        if self.rangs.is_empty() {
            self.rangs.push(Rang { demi: false, rot: vec![1; nc] });
        }
        for r in &mut self.rangs {
            let modele = r.rot.last().copied().unwrap_or(1);
            r.rot.resize(nc, modele);
            for v in &mut r.rot {
                *v = v.signum();
                if r.demi && *v == 0 {
                    *v = 1;
                }
            }
        }
        self.repetitions = self.repetitions.clamp(1, 50);
        self.limite_flotte = self.limite_flotte.clamp(1, 50);
        if !self.rayon_mm.is_finite() {
            self.rayon_mm = rayon_conseille(self.nb_trous);
        }
        self.rayon_mm = self.rayon_mm.clamp(10.0, 100.0);
        if !self.limite_torsion.is_finite() {
            self.limite_torsion = 10.0;
        }
    }

    pub fn total(&self) -> usize {
        self.rangs.len() * self.repetitions
    }

    /// Angle d'un trou en degrés ; `etat` peut être fractionnaire (dessin).
    pub fn angle(&self, trou: usize, etat: f32) -> f32 {
        let pair = self.nb_trous % 2 == 0;
        let decalage = if pair != self.pointe { 1.0 } else { 0.0 };
        90.0 + (decalage + 2.0 * trou as f32 + etat) * 180.0 / self.nb_trous as f32
    }

    pub fn hauteur(&self, trou: usize, etat: i32) -> f32 {
        self.angle(trou, etat as f32).to_radians().sin()
    }

    /// Ouverture retenue pour la trame. Toutes les cartes ont la même parité
    /// d'état, donc les mêmes hauteurs de trous : une seule suffit.
    pub fn ouverture(&self, etat: i32, passage: usize) -> Ouverture {
        let mut h: Vec<f32> = (0..self.nb_trous).map(|k| self.hauteur(k, etat)).collect();
        if self.ame {
            h.push(0.0);
        }
        h.sort_by(f32::total_cmp);
        let ouvertures: Vec<Ouverture> = h
            .windows(2)
            .filter(|w| w[1] - w[0] > 0.05)
            .map(|w| Ouverture { seuil: (w[0] + w[1]) / 2.0, ecart: w[1] - w[0] })
            .collect();
        let cote = match self.foule {
            Foule::Auto => 0,
            Foule::Basse => -1,
            Foule::Haute => 1,
            Foule::Alternee => if passage % 2 == 0 { -1 } else { 1 },
        };
        let mut choix: Option<Ouverture> = None;
        for o in ouvertures.iter().filter(|o| cote as f32 * o.seuil > -1e-3) {
            // À égalité, la plus basse (rencontrée la première) est gardée.
            if choix.is_none_or(|c| o.ecart > c.ecart + 1e-3) {
                choix = Some(*o);
            }
        }
        choix.unwrap_or(ouvertures[0])
    }

    pub fn simuler(&self) -> Simulation {
        let nc = self.cartes.len();
        let total = self.total();
        let mut etat: Vec<i32> = self.cartes.iter().map(|c| -2 * c.depart as i32).collect();
        let mut cumul = vec![0i32; nc];
        let mut extreme = vec![0i32; nc];
        let mut sim = Simulation { etats: vec![etat.clone()], ..Default::default() };
        for p in 0..total {
            let r = &self.rangs[p % self.rangs.len()];
            let pas = if r.demi { 1 } else { 2 };
            for c in 0..nc {
                let d = r.rot[c] as i32 * pas;
                etat[c] -= d;
                cumul[c] += d;
                if cumul[c].abs() > extreme[c].abs() {
                    extreme[c] = cumul[c];
                }
            }
            sim.foules.push(self.ouverture(etat[0], p));
            sim.etats.push(etat.clone());
        }
        let tour = 2.0 * self.nb_trous as f32;
        sim.torsion = (0..nc)
            .map(|c| (cumul[c] as f32 / tour, extreme[c] as f32 / tour))
            .collect();

        for c in 0..nc {
            for k in 0..self.nb_trous {
                if self.cartes[c].fils[k].is_none() {
                    continue;
                }
                let mut debut = 0;
                for p in 0..total {
                    let dessus = self.dessus(&sim, c, k, p);
                    if p + 1 == total || self.dessus(&sim, c, k, p + 1) != dessus {
                        let longueur = p + 1 - debut;
                        sim.flotte_max = sim.flotte_max.max(longueur);
                        if longueur > self.limite_flotte {
                            sim.flottes.push(Flotte { carte: c, trou: k, debut, longueur, dessus });
                        }
                        debut = p + 1;
                    }
                }
            }
        }
        sim.ame_liee = sim.foules.iter().any(|f| f.seuil > 0.0)
            && sim.foules.iter().any(|f| f.seuil < 0.0);
        sim
    }

    /// Le fil du trou `k` passe-t-il au-dessus de la trame n° `p` ?
    pub fn dessus(&self, sim: &Simulation, c: usize, k: usize, p: usize) -> bool {
        self.hauteur(k, sim.etats[p + 1][c]) > sim.foules[p].seuil
    }

    /// Ajoute les rangs inverses, dans l'ordre inverse : la torsion revient à zéro.
    pub fn ajouter_retour(&mut self) {
        let retour: Vec<Rang> = self
            .rangs
            .iter()
            .rev()
            .map(|r| Rang { demi: r.demi, rot: r.rot.iter().map(|v| -v).collect() })
            .collect();
        self.rangs.extend(retour);
        self.rangs.truncate(MAX_RANGS);
    }

    pub fn fraction(&self, demi: bool, lg: Langue) -> String {
        tr!(lg, "1/{} de tour", "1/{} turn", if demi { 2 * self.nb_trous } else { self.nb_trous })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Exemple {
    Diagonales,
    Chevrons,
    Losanges,
    Paquets,
    DemiPas,
    DoubleFace,
}

impl Exemple {
    pub const TOUS: [Exemple; 6] = [
        Exemple::Diagonales, Exemple::Chevrons, Exemple::Losanges,
        Exemple::Paquets, Exemple::DemiPas, Exemple::DoubleFace,
    ];

    pub fn nom(self, lg: Langue) -> &'static str {
        match self {
            Exemple::Diagonales => lg.t("Diagonales", "Diagonals"),
            Exemple::Chevrons => "Chevrons",
            Exemple::Losanges => lg.t("Losanges (aller-retour)", "Diamonds (there and back)"),
            Exemple::Paquets => lg.t("Paquets opposés", "Opposed packs"),
            Exemple::DemiPas => lg.t("Demi-pas", "Half steps"),
            Exemple::DoubleFace => lg.t("Damier double face (4 trous)", "Double-face checks (4 holes)"),
        }
    }

    pub fn creer(self, n: usize, nc: usize, ame: bool) -> Motif {
        let n = if self == Exemple::DoubleFace { 4 } else { n };
        let mut m = Motif::nouveau(n, nc);
        m.ame = ame && self != Exemple::DoubleFace;
        m.nom = self.nom(Langue::Francais).into();
        for (i, c) in m.cartes.iter_mut().enumerate() {
            c.fils = (0..MAX_TROUS).map(|k| Some(if k == 0 { 0 } else if k == 1 { 3 } else { 2 })).collect();
            c.ame = Some(1);
            c.depart = i % n;
        }
        let symetrique = |m: &mut Motif| {
            for i in 0..nc {
                let d = i.min(nc - 1 - i);
                m.cartes[i].depart = d % n;
                m.cartes[i].enfilage = if i < nc / 2 { Enfilage::Z } else { Enfilage::S };
            }
        };
        match self {
            Exemple::Diagonales => {}
            Exemple::Chevrons => symetrique(&mut m),
            Exemple::Losanges => {
                symetrique(&mut m);
                m.rangs.truncate(2 * n);
                m.ajouter_retour();
                m.limite_flotte = n.max(4); // le demi-tour allonge un flotté
            }
            Exemple::Paquets => {
                for i in 0..nc {
                    m.cartes[i].paquet = ((i / 2) % 2) as u8;
                }
                for (p, r) in m.rangs.iter_mut().enumerate() {
                    for i in 0..nc {
                        let sens = if (p / n) % 2 == 0 { 1 } else { -1 };
                        r.rot[i] = if (i / 2) % 2 == 0 { 1 } else { sens };
                    }
                }
            }
            Exemple::DemiPas => {
                symetrique(&mut m);
                m.rangs.iter_mut().for_each(|r| r.demi = true);
                m.limite_flotte = n + 1;
            }
            Exemple::DoubleFace => {
                for i in 0..nc {
                    let (a, b) = if (i / 2) % 2 == 0 { (1, 2) } else { (2, 1) };
                    m.cartes[i].depart = 0;
                    m.cartes[i].enfilage = if i % 2 == 0 { Enfilage::S } else { Enfilage::Z };
                    m.cartes[i].fils = [a, a, b, b, a, b].iter().map(|&x| Some(x)).collect();
                }
                let suite = [1, 1, -1, -1, 1, 1, -1, -1, 1, 1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1];
                m.rangs = suite.iter().map(|&v| Rang { demi: false, rot: vec![v; nc] }).collect();
            }
        }
        m.normaliser();
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dessus(m: &Motif, s: &Simulation, p: usize) -> Vec<usize> {
        (0..m.nb_trous).filter(|&k| m.dessus(s, 0, k, p)).map(|k| k + 1).collect()
    }

    #[test]
    fn repartition_des_fils() {
        // (trous, âme, pointe) -> fils du pourtour au-dessus de la trame, ouverture
        for (n, ame, pointe, attendu, ecart) in [
            (3, false, false, 1, 1.5),
            (4, false, false, 2, 1.4142),
            (4, true, false, 2, 0.7071),
            (5, false, false, 3, 1.1180),
            (5, true, false, 3, 0.8090),
            (5, true, true, 2, 0.8090),
            (6, false, true, 3, 1.0),
            (6, true, false, 4, 0.8660),
        ] {
            let mut m = Motif::nouveau(n, 4);
            m.ame = ame;
            m.pointe = pointe;
            let s = m.simuler();
            for p in 0..m.total() {
                assert_eq!(dessus(&m, &s, p).len(), attendu, "n={n} ame={ame} pointe={pointe}");
                assert!((s.foules[p].ecart - ecart).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn plages_de_cartes() {
        let rot = [1, 1, -1, 1, 0, -1, -1, -1];
        assert_eq!(plages(&rot, 1, Langue::Francais), "1-2, 4");
        assert_eq!(plages(&rot, -1, Langue::Francais), "3, 6-8");
        assert_eq!(plages(&rot, 0, Langue::Francais), "5");
        assert_eq!(plages(&[1, 1], 1, Langue::Francais), "toutes");
        assert_eq!(plages(&[1, 1], 1, Langue::Anglais), "all");
        assert_eq!(plages(&[1, 1], -1, Langue::Francais), "");
    }

    #[test]
    fn rotation_avant() {
        let mut m = Motif::nouveau(4, 1);
        m.cartes[0].depart = 2;
        // Trou 3 en haut côté tisserand ; après un quart avant, il passe au fond.
        assert!(m.angle(2, -4.0) > 90.0 && m.angle(2, -4.0) < 180.0);
        let s = m.simuler();
        assert_eq!(dessus(&m, &s, 0), vec![3, 4]);
        assert!(m.angle(2, s.etats[1][0] as f32) < 90.0);
    }

    #[test]
    fn tour_complet_et_retour() {
        for n in 3..=6 {
            let mut m = Motif::nouveau(n, 3);
            m.rangs.truncate(n);
            m.repetitions = 1;
            assert!((m.simuler().torsion[0].0 - 1.0).abs() < 1e-6);
            m.rangs[0].rot = vec![1, -1, 0];
            m.rangs[1].demi = true;
            m.ajouter_retour();
            let s = m.simuler();
            assert_eq!(s.etats[0], s.etats[2 * n]);
            assert!(s.torsion.iter().all(|t| t.0 == 0.0));
        }
    }

    #[test]
    fn demi_pas_garde_la_meme_posture() {
        let mut m = Motif::nouveau(5, 4);
        for (p, r) in m.rangs.iter_mut().enumerate() {
            r.demi = p % 3 == 0;
            r.rot = vec![1, -1, 0, 1];
        }
        m.normaliser();
        for e in m.simuler().etats {
            assert!(e.iter().all(|s| (s - e[0]).rem_euclid(2) == 0));
        }
    }

    #[test]
    fn flottes() {
        let mut m = Motif::nouveau(5, 1);
        m.limite_flotte = 3;
        let s = m.simuler();
        assert_eq!(s.flotte_max, 3);
        assert!(s.flottes.is_empty());
        m.rangs.iter_mut().for_each(|r| r.demi = true);
        assert_eq!(m.simuler().flotte_max, 5);
        m.rangs.iter_mut().for_each(|r| { r.demi = false; r.rot = vec![0] });
        assert_eq!(m.simuler().flotte_max, m.total());
    }

    #[test]
    fn ame_liee_seulement_si_la_trame_alterne() {
        let mut m = Motif::nouveau(5, 2);
        m.ame = true;
        assert!(!m.simuler().ame_liee);
        m.foule = Foule::Alternee;
        assert!(m.simuler().ame_liee);
    }

    #[test]
    fn double_face_couleurs_inversees() {
        let m = Exemple::DoubleFace.creer(4, 8, false);
        let s = m.simuler();
        // Au cœur d'un bloc, les deux fils du dessus ont la même couleur, l'autre est dessous.
        for c in 0..8 {
            let haut: Vec<_> = (0..4).filter(|&k| m.dessus(&s, c, k, 0)).map(|k| m.cartes[c].fils[k]).collect();
            let bas: Vec<_> = (0..4).filter(|&k| !m.dessus(&s, c, k, 0)).map(|k| m.cartes[c].fils[k]).collect();
            assert!(haut[0] == haut[1] && bas[0] == bas[1] && haut[0] != bas[0]);
        }
        assert_eq!(s.etats[0], s.etats[m.rangs.len()]);
    }

    #[test]
    fn fichier_aller_retour_et_reparation() {
        for e in Exemple::TOUS {
            for n in 3..=6 {
                for nc in [1, 2, 7, 60] {
                    let m = e.creer(n, nc, true);
                    m.simuler();
                    let txt = serde_json::to_string(&m).unwrap();
                    assert_eq!(serde_json::from_str::<Motif>(&txt).unwrap(), m);
                }
            }
        }
        let mut m = Motif::nouveau(5, 3);
        m.rangs.clear();
        m.palette.truncate(1);
        m.cartes[0].fils.clear();
        m.cartes[1].depart = 99;
        m.repetitions = 0;
        m.normaliser();
        m.simuler();
    }
}
