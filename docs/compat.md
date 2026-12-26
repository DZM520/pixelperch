# PixelPerch compatibility identity

LumenPerch is a rebrand of PixelPerch. User-visible names are LumenPerch, but
several **machine identity** strings must stay PixelPerch: existing certificates,
MSIX packages, Windows notification registration, Start-menu AppUserModelID and
already-trusted update signatures all depend on them. Changing any of them
would invalidate the embedded package, break notifications, or make installed
copies refuse updates.

The single source of truth for the Rust side is `src/compat.rs`; its unit test
checks the manifests and scripts below stay in sync.

| Value | Where it lives | Why it must stay PixelPerch |
| --- | --- | --- |
| `PACKAGE_NAME = "PixelPerch.Personal"` | `src/compat.rs`; `package/content/AppxManifest.xml` (`Identity Name`); `res/app.manifest` (`assemblyIdentity name`) | The sparse notification package is signed with this identity; changing it changes the package family and requires re-signing / new trust. |
| `SETUP_PACKAGE_NAME = "PixelPerch.SetupApp"` | `src/compat.rs`; `res/app.manifest` (`msix packageName`); packaging swap steps in `.github/workflows/build.yml` and `scripts/release.ps1` | The setup must not belong to the app package (Windows would close it during package removal). It is swapped to `PixelPerch.Personal` byte-for-byte when installed/portable; both names are deliberately the same length. |
| `PACKAGE_PUBLISHER = "CN=PixelPerch Dev"` / `PACKAGE_SUBJECT = "PixelPerch Dev"` | `src/compat.rs`; `package/content/AppxManifest.xml` (`Publisher`); `res/app.manifest` (`publisher`); `src/setup/identity.rs` (`SUBJECT`) | Matches the certificate in the embedded `.msix`; changing it makes Windows reject the package or ask everyone for administrator again. |
| `EXE_NAME = "pixelperch.exe"` | `src/compat.rs`; `src/setup/install.rs`; `package/content/AppxManifest.xml` (`Executable`); `package/store/AppxManifest.xml`; portable zip packaging in `.github/workflows/build.yml` and `scripts/release.ps1` | The package manifests launch this executable name; Windows grants notification identity only to it. |
| `APP_USER_MODEL_ID = "PixelPerch.Personal_m4v0krknvcxs2!PixelPerch"` | `src/compat.rs`; `src/setup/install.rs` | Derived from the package family name and application id; the Start-menu shortcut must match it or Windows groups/activates the app incorrectly. |
| `UPDATE_SIGN_DOMAIN = "PixelPerch update"` | `src/compat.rs`; `src/update/offer.rs` (`signed_text`); `scripts/sign-update.ps1` | Existing signed `update.json` offers sign this exact prefix. Any change invalidates old signatures. |
| `PACKAGE_VERSION = (1, 0, 2, 0)` | `src/compat.rs`; `package/content/AppxManifest.xml` (`Identity Version`) | Must match the embedded package version; changing it needs a new signed package (and certificate). |

## Do not change without re-packaging and a new certificate

- `package/content/AppxManifest.xml`
- `package/store/AppxManifest.xml` (Store identity `Rover1218.PixelPerch`
  belongs to Partner Center and cannot be changed here)
- `package/pixelperch.msix`, `pixelperch-win10.msix`, `pixelperch-arm64.msix`
  and their certificates
- `res/app.manifest`
- `res/update-key.txt` / `scripts/sign-update.ps1`

The Store manifest keeps its own Partner Center identity; changing it in the
repository would break Store updates. PixelPerch strings that remain in these
files are intentional compatibility baggage, not missed renames.

## What is user-visible and should say LumenPerch

- Executable delivered to users: `LumenPerch-Setup.exe`, `LumenPerch-portable-x64.zip`
  (inside, the exe is intentionally `pixelperch.exe`).
- Window titles, settings pages, notifications, README, download page,
  uninstall entry and shortcuts show **LumenPerch / LumenPerch 光栖**.
- The data folder remains `%LOCALAPPDATA%\LumenPerch\data` (installed copy) or
  `data\` next to the portable exe.

## How this is enforced

- `cargo test` runs `src/compat.rs` tests, which fail if `res/app.manifest`,
  `package/content/AppxManifest.xml`, `package/store/AppxManifest.xml`,
  `scripts/sign-update.ps1`, `src/setup/install.rs` or the packaging steps in
  `.github/workflows/build.yml` drift from the constants.
- `src/setup/identity.rs` tests verify `SUBJECT` and `belonging()`'s
  equal-length swap against the embedded manifest.