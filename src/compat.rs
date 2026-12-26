//! PixelPerch compatibility identity.
//!
//! Windows notifications, already trusted certificates, the Microsoft Store
//! listing and existing update signatures depend on these upstream strings.
//! Everything users read says "LumenPerch"; only the embedded identity stays
//! PixelPerch. Change the values here only together with the manifests,
//! package files, scripts and certificates listed in `docs/compat.md`.

/// Sparse package name in `package/content/AppxManifest.xml`.
pub const PACKAGE_NAME: &str = "PixelPerch.Personal";
/// Temporary package name in `res/app.manifest`; the setup swaps it for
/// `PACKAGE_NAME` once installed (same byte length).
pub const SETUP_PACKAGE_NAME: &str = "PixelPerch.SetupApp";
/// Certificate subject used by the notification package.
pub const PACKAGE_PUBLISHER: &str = "CN=PixelPerch Dev";
/// Bare subject matched when removing earlier certificates.
pub const PACKAGE_SUBJECT: &str = "PixelPerch Dev";
/// Name the sparse package manifest points at.
pub const EXE_NAME: &str = "pixelperch.exe";
/// Start-menu AppUserModelID of the sparse package.
pub const APP_USER_MODEL_ID: &str = "PixelPerch.Personal_m4v0krknvcxs2!PixelPerch";
/// Domain prefix of the signed update offer (`src/update/offer.rs` and
/// `scripts/sign-update.ps1` must stay in step).
pub const UPDATE_SIGN_DOMAIN: &str = "PixelPerch update";
/// Version of the embedded notification package.
pub const PACKAGE_VERSION: (u16, u16, u16, u16) = (1, 0, 2, 0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compatibility_identity_is_wired_everywhere() {
        let app = include_str!("../res/app.manifest");
        assert!(app.contains(&format!("publisher=\"{PACKAGE_PUBLISHER}\" packageName=\"{SETUP_PACKAGE_NAME}\"")));
        assert!(app.contains(&format!("name=\"{PACKAGE_NAME}\"")));
        assert!(PACKAGE_NAME.starts_with("PixelPerch.") && SETUP_PACKAGE_NAME.starts_with("PixelPerch."));
        assert_eq!(PACKAGE_NAME.len(), SETUP_PACKAGE_NAME.len(), "belonging() swaps equal-length names");

        let pkg = include_str!("../package/content/AppxManifest.xml");
        let (a, b, c, d) = PACKAGE_VERSION;
        assert!(pkg.contains(&format!("Name=\"{PACKAGE_NAME}\" Publisher=\"{PACKAGE_PUBLISHER}\" Version=\"{a}.{b}.{c}.{d}\"")));
        assert!(pkg.contains(&format!("Executable=\"{EXE_NAME}\"")));
        assert!(APP_USER_MODEL_ID.starts_with(PACKAGE_NAME));

        let store = include_str!("../package/store/AppxManifest.xml");
        assert!(store.contains(&format!("Executable=\"{EXE_NAME}\"")));

        let sign = include_str!("../scripts/sign-update.ps1");
        assert!(sign.contains(&format!("\"{UPDATE_SIGN_DOMAIN}`n")), "sign-update.ps1 signs the same domain");

        let install = include_str!("setup/install.rs");
        assert!(install.contains("crate::compat::EXE_NAME"));
        assert!(install.contains("crate::compat::APP_USER_MODEL_ID"));

        let workflow = include_str!("../.github/workflows/build.yml");
        for needle in [PACKAGE_NAME, SETUP_PACKAGE_NAME, EXE_NAME] {
            assert!(workflow.contains(needle), "build.yml must package with {needle}");
        }
    }
}