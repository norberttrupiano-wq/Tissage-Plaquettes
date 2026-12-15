//! Fiche HTML autonome, à ouvrir dans un navigateur puis à imprimer.

use crate::{langue::Langue, modele::*, rendu, tr};
use std::fmt::Write;

fn echapper(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn symbole(r: i8, lg: Langue) -> &'static str {
    match r { 1 => lg.t("AV", "F"), -1 => lg.t("AR", "B"), _ => "–" }
}

pub fn html(m: &Motif, sim: &Simulation, lg: Langue) -> String {
    let mut h = String::new();
    let nc = m.cartes.len();
    let pastille = |f: Option<usize>| match f {
        Some(i) => {
            let [r, g, b] = m.palette[i];
            let clair = r as u32 * 3 + g as u32 * 6 + b as u32 > 1300;
            format!("<td style=\"background:#{r:02x}{g:02x}{b:02x};color:{}\">{}</td>", if clair { "#000" } else { "#fff" }, i + 1)
        }
        None => tr!(lg, "<td>vide</td>", "<td>empty</td>"),
    };
    let _ = write!(h, "<!DOCTYPE html><html lang=\"{1}\"><meta charset=\"utf-8\"><title>{0}</title><style>
body{{font:14px/1.4 system-ui,sans-serif;margin:24px;color:#222}}h1{{margin:0 0 4px}}h2{{margin:22px 0 6px;font-size:17px}}
table{{border-collapse:collapse}}td,th{{border:1px solid #999;padding:2px 5px;text-align:center;min-width:20px;font-size:12px}}
th{{background:#eee}}td.arriere{{background:#ccc}}.faces{{display:flex;gap:40px;flex-wrap:wrap}}
*{{-webkit-print-color-adjust:exact;print-color-adjust:exact}}tr{{break-inside:avoid}}@media print{{body{{margin:0}}}}
</style><h1>{0}</h1>", echapper(&m.nom), lg.t("fr", "en"));
    h.push_str(&tr!(lg,
        "<p>{} cartes, {} à {} trous{}. {} passages par motif, {} répétition(s).<br>Départ : cartes {}.</p>",
        "<p>{} cards, {} with {} holes{}. {} picks per pattern, {} repeat(s).<br>Start: cards {}.</p>",
        nc, nom_forme(m.nb_trous, lg).to_lowercase(), m.nb_trous,
        if m.ame { lg.t(" avec fil d'âme", " and a core thread") } else { "" },
        m.rangs.len(), m.repetitions,
        if m.pointe { lg.t("sur la pointe", "on a point") } else { lg.t("posées sur un côté", "resting on a side") }));

    h.push_str(lg.t("<h2>Enfilage</h2><table><tr><th>Carte</th>", "<h2>Threading</h2><table><tr><th>Card</th>"));
    for c in 1..=nc { let _ = write!(h, "<th>{c}</th>"); }
    for k in 0..m.nb_trous {
        let _ = write!(h, "</tr><tr><th>{} {}</th>", lg.t("Trou", "Hole"), k + 1);
        for c in &m.cartes { h.push_str(&pastille(c.fils[k])); }
    }
    if m.ame {
        h.push_str("</tr><tr><th>Centre</th>");
        for c in &m.cartes { h.push_str(&pastille(c.ame)); }
    }
    h.push_str(lg.t("</tr><tr><th>Enfilage</th>", "</tr><tr><th>Threading</th>"));
    for c in &m.cartes { let _ = write!(h, "<td>{:?}</td>", c.enfilage); }
    h.push_str(lg.t("</tr><tr><th>Trou en haut au départ</th>", "</tr><tr><th>Hole on top at the start</th>"));
    for c in &m.cartes { let _ = write!(h, "<td>{}</td>", c.depart + 1); }
    h.push_str(lg.t("</tr></table><p>Les numéros dans les cases sont ceux des couleurs. Trou en haut : s'il y en a deux, celui du côté du tisserand.
Cartes montées avec le haut des chiffres gravés vers la droite. S : vue de dessus, la carte penche comme « \\ » ; Z : comme « / ».</p>",
        "</tr></table><p>The numbers in the cells are the colour numbers. Hole on top: if there are two, the one on the weaver's side.
Cards mounted with the top of the engraved numbers towards the right. S: seen from above, the card leans like “\\”; Z: like “/”.</p>"));

    h.push_str(lg.t("<h2>Fils à préparer</h2><table><tr><th>Couleur</th><th>Nombre de fils</th></tr>", "<h2>Threads to prepare</h2><table><tr><th>Colour</th><th>Number of threads</th></tr>"));
    for i in 0..m.palette.len() {
        let nb = m.cartes.iter().map(|c| {
            c.fils[..m.nb_trous].iter().filter(|f| **f == Some(i)).count() + (m.ame && c.ame == Some(i)) as usize
        }).sum::<usize>();
        if nb > 0 { let _ = write!(h, "<tr>{}<td>{nb}</td></tr>", pastille(Some(i))); }
    }
    h.push_str("</table>");

    h.push_str(lg.t("<h2>Rotations</h2><p>Tourner, puis passer la trame. AV : le haut de la carte s'éloigne du tisserand ; AR : il revient vers lui ; – : ne pas tourner.</p><table><tr><th>Passage</th><th>Angle</th>", "<h2>Turns</h2><p>Turn, then pass the weft. F: the top of the card moves away from the weaver; B: it comes back towards them; –: do not turn.</p><table><tr><th>Pick</th><th>Angle</th>"));
    for c in 1..=nc { let _ = write!(h, "<th>{c}</th>"); }
    h.push_str("</tr>");
    for (p, r) in m.rangs.iter().enumerate() {
        let _ = write!(h, "<tr><th>{}</th><td>{}</td>", p + 1, m.fraction(r.demi, lg));
        let classe = |v: i8| if v < 0 { "arriere" } else { "" };
        if r.rot.iter().all(|v| *v == r.rot[0]) {
            let _ = write!(h, "<td class=\"{}\" colspan=\"{nc}\">{}{}</td>", classe(r.rot[0]), symbole(r.rot[0], lg), lg.t(" : toutes", ": all"));
        } else {
            for &v in &r.rot { let _ = write!(h, "<td class=\"{}\">{}</td>", classe(v), symbole(v, lg)); }
        }
        h.push_str("</tr>");
    }
    let n = m.total().min(120);
    h.push_str(&tr!(lg,
        "</table><h2>Aperçu ({n} passages, le début est en bas)</h2><div class=\"faces\"><div>Endroit<br>{}</div><div>Envers<br>{}</div></div><p><small>{}</small></p></html>",
        "</table><h2>Preview ({n} picks, the start is at the bottom)</h2><div class=\"faces\"><div>Front<br>{}</div><div>Back<br>{}</div></div><p><small>{}</small></p></html>",
        rendu::svg(m, sim, false, n, 16.0), rendu::svg(m, sim, true, n, 16.0), lg.programme()));
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fiches_des_exemples() {
        // TISSAGE_SORTIE=dossier : conserve les fiches et motifs pour les regarder.
        let dossier = std::env::var_os("TISSAGE_SORTIE").map(std::path::PathBuf::from);
        for n in 3..=6 {
            for e in Exemple::TOUS {
                let mut m = e.creer(n, 12, n == 5);
                m.nom = "Essai <1> & \"2\"".into();
                m.cartes[0].fils[1] = None;
                let h = html(&m, &m.simuler(), Langue::Francais);
                assert!(h.contains("Programme de Gestion de Tissage avec Plaquettes") && h.contains("Essai &lt;1&gt;") && h.ends_with("</html>") && !h.contains("NaN"));
                let en = html(&m, &m.simuler(), Langue::Anglais);
                assert!(en.contains("<html lang=\"en\">") && en.contains("Threads to prepare") && en.ends_with("</html>"));
                assert!(!en.contains(|c| "éèêàçùâÉÀ«»".contains(c)) && !en.contains(" : "));
                if let Some(d) = &dossier {
                    std::fs::write(d.join(format!("{n}_{e:?}_en.html")), en).unwrap();
                    std::fs::write(d.join(format!("{n}_{e:?}.html")), h).unwrap();
                    let f = Fichier { format: "tissage_plaquettes".into(), version: 1, motif: e.creer(n, 8, n == 5), passage: 0 };
                    std::fs::write(d.join(format!("{n}_{e:?}.json")), serde_json::to_string(&f).unwrap()).unwrap();
                }
            }
        }
    }
}
