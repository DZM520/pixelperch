from pathlib import Path

def replace(path, old, new):
    p = Path(path)
    s = p.read_text(encoding='utf-8')
    assert s.count(old) == 1, (path, s.count(old), old[:60])
    p.write_text(s.replace(old, new), encoding='utf-8', newline='\n')

replace(
    'src/setup/install.rs',
    'pub const EXE: &str = "lumenperch.exe";\nconst NEW: &str = "lumenperch.new";\n/// What an update took the place of.\nconst OLD: &str = "lumenperch.old";',
    '/// The embedded package manifest (package/pixelperch.msix) names this\n/// executable; Windows only gives that name the app\'s notification identity.\npub const EXE: &str = "pixelperch.exe";\nconst NEW: &str = "pixelperch.new";\n/// What an update took the place of.\nconst OLD: &str = "pixelperch.old";',
)

replace('src/taskmgr/calc.rs', 'const PROTECTED: [&str; 13] = [', 'const PROTECTED: [&str; 14] = [')
replace('src/taskmgr/calc.rs', '    "lumenperch.exe",\n];', '    "lumenperch.exe",\n    "pixelperch.exe",\n];')
replace(
    'src/taskmgr/calc.rs',
    '        assert!(is_protected("LumenPerch.exe"));',
    '        assert!(is_protected("LumenPerch.exe"));\n        assert!(is_protected("PixelPerch.exe"));',
)

replace(
    'scripts/release.ps1',
    '        # Named as the app, not as a setup (see src\\setup\\identity.rs): else\n        # Windows never gives it notifications (#253).',
    '        # Keep the executable name the embedded package manifest expects\n        # (pixelperch.exe), or Windows won\'t give it notifications (#253).',
)
replace(
    'scripts/release.ps1',
    '        [IO.File]::WriteAllBytes("$box\\LumenPerch\\lumenperch.exe", $latin.GetBytes($program.Replace($asSetup, \'packageName="PixelPerch.Personal"\')))',
    '        [IO.File]::WriteAllBytes("$box\\LumenPerch\\pixelperch.exe", $latin.GetBytes($program.Replace($asSetup, \'packageName="PixelPerch.Personal"\')))',
)
replace('scripts/install.ps1', 'Write-Host "Installed to $appDir\\lumenperch.exe"', 'Write-Host "Installed to $appDir\\pixelperch.exe"')
print('patch2 applied')
