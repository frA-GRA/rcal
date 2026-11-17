// Schema version → cfg flags. `include!`d by build.rs; unit tested via tests/schema_version.rs.

/// UCI versions that hand-written code gates on with `uci_ge_M_m`. Add an entry to support
/// a new version.
const KNOWN_UCI: &[(u32, u32)] = &[(2, 3), (2, 5)];

/// A-GRA ASK schema versions and the UCI version each is based on.
const ASK_TO_UCI: &[(&str, (u32, u32, u32))] = &[("006.0.ASK", (2, 3, 0))];

/// Map an XSD `version=` attribute (e.g. `002.5.0`, `006.0.ASK`) to its UCI version and
/// whether it is an A-GRA ASK.
fn uci_version(raw: &str) -> Option<((u32, u32, u32), bool)> {
    if let Some(&(_, v)) = ASK_TO_UCI.iter().find(|(ask, _)| *ask == raw) {
        return Some((v, true));
    }
    let parts: Vec<u32> = raw
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [major, minor, patch] = parts[..] else {
        return None;
    };
    Some(((major, minor, patch), false))
}

/// Every cfg that `version_cfgs` can set, in `rustc-check-cfg` form.
fn check_cfgs() -> Vec<String> {
    let mut cfgs = vec![
        "cfg(uci_schema_version, values(any()))".to_string(),
        "cfg(uci_version, values(any()))".to_string(),
        "cfg(agra)".to_string(),
    ];
    cfgs.extend(
        KNOWN_UCI
            .iter()
            .map(|(m, n)| format!("cfg(uci_ge_{m}_{n})")),
    );
    cfgs
}

/// The cfgs to set for an XSD `version=` attribute, in `rustc-cfg` form.
///
/// An unrecognized version only gets `uci_schema_version`.
fn version_cfgs(raw: &str) -> Vec<String> {
    let mut cfgs = vec![format!("uci_schema_version=\"{raw}\"")];
    let Some(((major, minor, patch), ask)) = uci_version(raw) else {
        return cfgs;
    };
    cfgs.push(format!("uci_version=\"{major}.{minor}.{patch}\""));
    if ask {
        cfgs.push("agra".to_string());
    }
    cfgs.extend(
        KNOWN_UCI
            .iter()
            .filter(|&&known| known <= (major, minor))
            .map(|(m, n)| format!("uci_ge_{m}_{n}")),
    );
    cfgs
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn uci_2_5() {
        assert_eq!(uci_version("002.5.0"), Some(((2, 5, 0), false)));
        assert_eq!(
            version_cfgs("002.5.0"),
            [
                "uci_schema_version=\"002.5.0\"",
                "uci_version=\"2.5.0\"",
                "uci_ge_2_3",
                "uci_ge_2_5",
            ]
        );
    }

    #[test]
    fn agra_ask_maps_to_uci_2_3() {
        assert_eq!(uci_version("006.0.ASK"), Some(((2, 3, 0), true)));
        assert_eq!(
            version_cfgs("006.0.ASK"),
            [
                "uci_schema_version=\"006.0.ASK\"",
                "uci_version=\"2.3.0\"",
                "agra",
                "uci_ge_2_3",
            ]
        );
    }

    #[test]
    fn unknown_version() {
        assert_eq!(uci_version("007.0.ASK"), None);
        assert_eq!(uci_version("2.5"), None);
        assert_eq!(
            version_cfgs("007.0.ASK"),
            ["uci_schema_version=\"007.0.ASK\""]
        );
    }

    #[test]
    fn check_cfgs_cover_known_versions() {
        let check = check_cfgs();
        assert!(check.contains(&"cfg(uci_ge_2_3)".to_string()));
        assert!(check.contains(&"cfg(uci_ge_2_5)".to_string()));
    }
}
