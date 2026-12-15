//! Géométrie du dessin, commune à l'écran et à la fiche SVG.
//!
//! Chaque carte forme une cordelette : on suit vraiment chaque fil sur son
//! hélice. Position latérale = cosinus de l'angle, profondeur = sinus.

use crate::modele::*;

pub struct Ligne {
    pub a: (f32, f32),
    pub b: (f32, f32),
    pub epaisseur: f32,
    pub couleur: [u8; 3],
}

fn ombrer(c: [u8; 3], f: f32) -> [u8; 3] {
    c.map(|v| (v as f32 * f).clamp(0.0, 255.0) as u8)
}

/// Le fil `k` est-il du côté regardé au passage `p` ?
fn visible(m: &Motif, sim: &Simulation, c: usize, k: usize, p: i64, envers: bool) -> bool {
    p >= 0 && (p as usize) < sim.foules.len() && m.dessus(sim, c, k, p as usize) != envers
}

/// Point isolé : le fil n'affleure que pour un seul passage.
fn isole(m: &Motif, sim: &Simulation, c: usize, k: usize, p: i64, envers: bool) -> bool {
    visible(m, sim, c, k, p, envers)
        && p > 0
        && (p as usize) + 1 < sim.foules.len()
        && !visible(m, sim, c, k, p - 1, envers)
        && !visible(m, sim, c, k, p + 1, envers)
}

/// Vrai si un flotté d'au moins 3 passages voisine avec un point isolé : dans
/// l'étoffe tassée, il s'étale et le recouvre (effet double face).
fn recouvre(m: &Motif, sim: &Simulation, c: usize, p: i64, envers: bool) -> bool {
    let fils = || (0..m.nb_trous).filter(|&k| m.cartes[c].fils[k].is_some());
    fils().any(|k| isole(m, sim, c, k, p, envers))
        && fils().any(|k| {
            (p - 2..=p).any(|d| (d..d + 3).all(|q| visible(m, sim, c, k, q, envers)))
        })
}

/// Dessine la carte `c` au passage `p`, centrée sur `centre` (y vers le bas,
/// le tissage progresse vers le haut). Les lignes sortent du fond vers l'avant.
pub fn cellule(
    m: &Motif, sim: &Simulation, c: usize, p: usize, envers: bool,
    centre: (f32, f32), lx: f32, ly: f32, sortie: &mut Vec<Ligne>,
) {
    const DIV: usize = 4;
    let e = |q: usize| sim.etats[q.min(sim.etats.len() - 1)][c] as f32;
    let (avant, ici, apres) = (e(p), e(p + 1), e(p + 2));
    let etat = |t: f32| {
        if t < 0.0 { ici + (avant - ici) * -t } else { ici + (apres - ici) * t }
    };
    let face = if envers { -1.0 } else { 1.0 };
    let carte = &m.cartes[c];
    let main = if carte.enfilage == Enfilage::S { -1.0 } else { 1.0 } * face;
    let fin = (lx * 0.42).max(1.0);
    // Étalement : 1 au cœur d'un recouvrement, en transition douce entre passages.
    let et = |q: i64| if recouvre(m, sim, c, q, envers) { 1.0f32 } else { 0.0 };
    let (e0, e1, e2) = (et(p as i64 - 1), et(p as i64), et(p as i64 + 1));
    let etal = |t: f32| {
        let voisin = if t < 0.0 { e0 } else { e2 };
        e1 + (voisin - e1) * t.abs()
    };

    let mut morceaux: Vec<(f32, Ligne)> = Vec::with_capacity(32);
    morceaux.push((
        sim.foules[p].seuil * face,
        Ligne {
            a: (centre.0 - lx * 0.52, centre.1),
            b: (centre.0 + lx * 0.52, centre.1),
            epaisseur: ly * 0.62,
            couleur: ombrer(m.trame, 0.85),
        },
    ));
    let bord = |t: f32| if t.abs() > 0.49 { t * 1.06 } else { t }; // évite les joints visibles
    for k in 0..m.nb_trous {
        let Some(i) = carte.fils[k] else { continue };
        let enfoui = if e1 > 0.0 && isole(m, sim, c, k, p as i64, envers) { 1.3 } else { 0.0 };
        let point = |t: f32| {
            let a = m.angle(k, etat(t)).to_radians();
            let x = main * a.cos() * lx * (0.29 - 0.23 * etal(t));
            ((centre.0 + x, centre.1 - bord(t) * ly), a.sin() * face)
        };
        for d in 0..DIV {
            let t0 = d as f32 / DIV as f32 - 0.5;
            let (a, pa) = point(t0);
            let (b, pb) = point(t0 + 1.0 / DIV as f32);
            let brut = (pa + pb) / 2.0;
            let prof = brut - enfoui;
            let large = fin * (1.0 + 1.15 * etal(t0 + 0.5 / DIV as f32));
            let couleur = ombrer(m.palette[i], 0.78 + 0.22 * prof);
            morceaux.push((prof, Ligne { a, b, epaisseur: large, couleur }));
        }
    }
    if let (true, Some(i)) = (m.ame, carte.ame) {
        morceaux.push((0.0, Ligne {
            a: (centre.0, centre.1 + ly * 0.53),
            b: (centre.0, centre.1 - ly * 0.53),
            epaisseur: fin,
            couleur: ombrer(m.palette[i], 0.78),
        }));
    }
    morceaux.sort_by(|x, y| x.0.total_cmp(&y.0));
    for (_, l) in morceaux {
        sortie.push(Ligne { epaisseur: l.epaisseur + (lx * 0.07).max(0.8), couleur: ombrer(l.couleur, 0.5), ..l });
        sortie.push(l);
    }
}

pub fn svg(m: &Motif, sim: &Simulation, envers: bool, passages: usize, lx: f32) -> String {
    use std::fmt::Write;
    let ly = lx * 0.62;
    let nc = m.cartes.len();
    let (w, h) = (nc as f32 * lx + 8.0, passages as f32 * ly + 8.0);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"0 0 {w:.1} {h:.1}\">");
    let mut lignes = vec![];
    for p in 0..passages {
        for c in 0..nc {
            let col = if envers { nc - 1 - c } else { c };
            let centre = (4.0 + (col as f32 + 0.5) * lx, h - 4.0 - (p as f32 + 0.5) * ly);
            cellule(m, sim, c, p, envers, centre, lx, ly, &mut lignes);
        }
    }
    for l in lignes {
        let [r, g, b] = l.couleur;
        let _ = write!(s, "<path d=\"M{:.1} {:.1}L{:.1} {:.1}\" stroke=\"#{r:02x}{g:02x}{b:02x}\" stroke-width=\"{:.1}\"/>",
            l.a.0, l.a.1, l.b.0, l.b.1, l.epaisseur);
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Enfilage S + rotation avant : le fil visible doit pencher comme « \ ».
    #[test]
    fn sens_de_l_oblique() {
        for (enf, rot, attendu) in [(Enfilage::S, 1, -1.0), (Enfilage::S, -1, 1.0), (Enfilage::Z, 1, 1.0), (Enfilage::Z, -1, -1.0)] {
            for envers in [false, true] {
                let mut m = Motif::nouveau(4, 1);
                m.cartes[0].enfilage = enf;
                m.rangs.iter_mut().for_each(|r| r.rot[0] = rot);
                let sim = m.simuler();
                let mut v = vec![];
                cellule(&m, &sim, 0, 3, envers, (0.0, 0.0), 20.0, 12.0, &mut v);
                let l = v.last().unwrap(); // le plus en avant
                let dx = (l.b.0 - l.a.0) * (l.a.1 - l.b.1).signum();
                // La torsion d'une corde a la même main vue des deux côtés.
                assert_eq!(dx.signum(), attendu, "{enf:?} {rot} envers={envers}");
            }
        }
    }
}
