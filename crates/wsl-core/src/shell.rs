//! Choix du PowerShell des terminaux : PowerShell 7 (`pwsh.exe`) si présent, sinon Windows PowerShell 5.1.
//! Fonctions pures (chemins Windows traités comme du texte) : testables sous Linux.

/// Réglage de l'utilisateur (`app.json`, clé `powershell`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellPref {
    /// pwsh.exe s'il est trouvé, sinon Windows PowerShell.
    Auto,
    /// pwsh.exe ; repli sur Windows PowerShell s'il est introuvable.
    Pwsh,
    /// Toujours Windows PowerShell 5.1 (powershell.exe).
    Windows,
}

impl ShellPref {
    pub fn parse(s: &str) -> ShellPref {
        match s.trim().to_ascii_lowercase().as_str() {
            "pwsh" => ShellPref::Pwsh,
            "windows" => ShellPref::Windows,
            _ => ShellPref::Auto,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ShellPref::Auto => "auto",
            ShellPref::Pwsh => "pwsh",
            ShellPref::Windows => "windows",
        }
    }
}

/// Premier `pwsh.exe` trouvé : d'abord les dossiers du PATH, puis `<Program Files>\PowerShell\7`.
/// `exists` teste l'existence d'un fichier (injecté pour les tests).
pub fn find_pwsh(
    path_var: &str,
    program_files: &[String],
    exists: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let join = |dir: &str| format!("{}\\pwsh.exe", dir.trim_end_matches('\\'));
    let from_path = path_var
        .split(';')
        .map(|d| d.trim().trim_matches('"'))
        .filter(|d| !d.is_empty())
        .map(join);
    let from_pf = program_files
        .iter()
        .filter(|d| !d.trim().is_empty())
        .map(|d| join(&format!("{}\\PowerShell\\7", d.trim_end_matches('\\'))));
    from_path.chain(from_pf).find(|p| exists(p))
}

/// Programme à lancer : chemin de pwsh.exe, ou `powershell.exe` (5.1, résolu par Windows).
pub fn resolve_shell(pref: ShellPref, pwsh: Option<&str>) -> String {
    match (pref, pwsh) {
        (ShellPref::Windows, _) | (_, None) => "powershell.exe".to_string(),
        (_, Some(p)) => p.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PF: &str = "C:\\Program Files";
    fn has(files: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |p| files.contains(&p)
    }

    #[test]
    fn pref_parse() {
        assert_eq!(ShellPref::parse("pwsh"), ShellPref::Pwsh);
        assert_eq!(ShellPref::parse(" Windows "), ShellPref::Windows);
        assert_eq!(ShellPref::parse("auto"), ShellPref::Auto);
        assert_eq!(ShellPref::parse(""), ShellPref::Auto);
        assert_eq!(ShellPref::parse("n'importe quoi"), ShellPref::Auto);
        assert_eq!(ShellPref::parse(ShellPref::Pwsh.as_str()), ShellPref::Pwsh);
    }

    #[test]
    fn path_wins_over_program_files() {
        let f = has(&[
            "D:\\tools\\pwsh.exe",
            "C:\\Program Files\\PowerShell\\7\\pwsh.exe",
        ]);
        let r = find_pwsh("C:\\Windows;D:\\tools\\", &[PF.into()], &f);
        assert_eq!(r.as_deref(), Some("D:\\tools\\pwsh.exe"));
    }

    #[test]
    fn falls_back_to_program_files() {
        let f = has(&["C:\\Program Files\\PowerShell\\7\\pwsh.exe"]);
        let r = find_pwsh("C:\\Windows;;\"C:\\bin\"", &[PF.into()], &f);
        assert_eq!(
            r.as_deref(),
            Some("C:\\Program Files\\PowerShell\\7\\pwsh.exe")
        );
    }

    #[test]
    fn second_program_files_and_quoted_path() {
        let f = has(&[
            "C:\\bin\\pwsh.exe",
            "C:\\Program Files (x86)\\PowerShell\\7\\pwsh.exe",
        ]);
        assert_eq!(
            find_pwsh("\"C:\\bin\"", &[], &f).as_deref(),
            Some("C:\\bin\\pwsh.exe")
        );
        let r = find_pwsh("", &[PF.into(), "C:\\Program Files (x86)".into()], &f);
        assert_eq!(
            r.as_deref(),
            Some("C:\\Program Files (x86)\\PowerShell\\7\\pwsh.exe")
        );
    }

    #[test]
    fn not_found() {
        assert_eq!(find_pwsh("C:\\Windows", &[PF.into()], &has(&[])), None);
    }

    #[test]
    fn resolve() {
        let p = "C:\\x\\pwsh.exe";
        assert_eq!(resolve_shell(ShellPref::Auto, Some(p)), p);
        assert_eq!(resolve_shell(ShellPref::Pwsh, Some(p)), p);
        assert_eq!(resolve_shell(ShellPref::Windows, Some(p)), "powershell.exe");
        assert_eq!(resolve_shell(ShellPref::Auto, None), "powershell.exe");
        assert_eq!(resolve_shell(ShellPref::Pwsh, None), "powershell.exe");
    }
}
