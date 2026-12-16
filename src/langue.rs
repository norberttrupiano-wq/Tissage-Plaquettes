//! Langue de l'interface : chaque texte est écrit en français et en anglais, côte à côte.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Langue {
    Francais,
    Anglais,
}

impl Langue {
    pub const TOUTES: [(Langue, &'static str); 2] = [(Langue::Francais, "Français"), (Langue::Anglais, "English")];

    pub fn t(self, francais: &'static str, anglais: &'static str) -> &'static str {
        match self { Langue::Francais => francais, Langue::Anglais => anglais }
    }

    /// Sigle, version et nom complet du programme.
    pub fn programme(self) -> &'static str {
        self.t("PGTP 1.1 – Programme de Gestion de Tissage avec Plaquettes", "PGTP 1.1 – Tablet Weaving Management Program")
    }

    fn code(self) -> &'static str { self.t("fr", "en") }

    /// Préférence enregistrée dans le dossier de réglages ; français par défaut.
    pub fn lire(dossier: Option<&Path>) -> Self {
        let texte = dossier.and_then(|d| std::fs::read_to_string(d.join("langue.txt")).ok());
        match texte.as_deref().map(str::trim) { Some("en") => Langue::Anglais, _ => Langue::Francais }
    }

    pub fn enregistrer(self, dossier: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dossier)?;
        std::fs::write(dossier.join("langue.txt"), self.code())
    }
}

/// Dossier des réglages de l'utilisateur.
pub fn dossier_reglages() -> Option<PathBuf> {
    let var = |nom| std::env::var_os(nom).map(PathBuf::from);
    var("APPDATA").or_else(|| var("XDG_CONFIG_HOME")).or_else(|| Some(var("HOME")?.join(".config")))
        .map(|d| d.join("tissage_plaquettes"))
}

/// Comme `format!`, avec le modèle français puis le modèle anglais.
#[macro_export]
macro_rules! tr {
    ($lg:expr, $fr:literal, $en:literal $(, $a:expr)* $(,)?) => {
        match $lg {
            $crate::langue::Langue::Francais => format!($fr $(, $a)*),
            $crate::langue::Langue::Anglais => format!($en $(, $a)*),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choix_memorise() {
        let d = std::env::temp_dir().join(format!("tissage_langue_{}", std::process::id()));
        assert_eq!(Langue::lire(None), Langue::Francais);
        assert_eq!(Langue::lire(Some(&d)), Langue::Francais);
        for (l, _) in Langue::TOUTES {
            l.enregistrer(&d).unwrap();
            assert_eq!(Langue::lire(Some(&d)), l);
        }
        std::fs::remove_dir_all(d).unwrap();
    }
}
