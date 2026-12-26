//! Tests for `src/taskbar/jumplist.rs`, kept in a child module so they see the same private items.

use super::*;

fn test_item(label: &str, args: &str) -> JumpItem {
    JumpItem {
        label: label.to_string(),
        icon_location: None,
        icon_target: None,
        icon_pidl: None,
        action: JumpAction::Uwp { aumid: "App!Id".to_string(), args: args.to_string() },
    }
}

#[test]
fn appid_hash_matches_windows_jump_list_file_names() {
    assert_eq!(appid_hash("Microsoft.Windows.Explorer"), "f01b4d95cf55d32a");
    assert_eq!(appid_hash("microsoft.windows.explorer"), "f01b4d95cf55d32a");
    assert_eq!(appid_hash("Chrome"), "5d696d521de238c3");
    assert_eq!(appid_hash("308046B0AF4A39CB"), "6824f4a902c78fbd");
    // Windows omits leading zeros in Jump List filenames when the top nibble is 0.
    let short = (0..1000).map(|n| format!("app{n}")).find(|s| appid_hash(s).len() < 16).expect("has <16 hex hash");
    let h = appid_hash(&short);
    assert!(h.len() < 16 && !h.starts_with('0'), "unexpected hash: {h}");
}

#[test]
fn known_folder_normalization_picks_the_longest_matching_prefix() {
    let folders = vec![
        (r"C:\Windows".to_string(), "{F38BF404-1D43-42F2-9305-67DE0B28FC23}"),
        (r"C:\Windows\System32".to_string(), "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}"),
        (r"C:\Program Files".to_string(), "{6D809377-6AF0-444B-8957-A3773F02200E}"),
    ];
    assert_eq!(
        normalize_known_folder(r"c:\windows\system32\notepad.exe", &folders),
        Some(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\notepad.exe".to_string())
    );
    assert_eq!(
        normalize_known_folder(r"C:\Program Files\App\app.exe", &folders),
        Some(r"{6D809377-6AF0-444B-8957-A3773F02200E}\App\app.exe".to_string())
    );
    assert_eq!(normalize_known_folder(r"D:\Tools\tool.exe", &folders), None);
}

#[test]
fn candidate_app_ids_prefer_aumid_and_explorer_id_without_duplicates() {
    let folders = vec![(r"C:\Windows".to_string(), "{F38BF404-1D43-42F2-9305-67DE0B28FC23}")];
    assert_eq!(
        candidate_app_ids(Some("MyApp.Id"), Some("shell:AppsFolder\\MyApp.Id"), r"C:\Apps\my.exe", &folders),
        vec!["MyApp.Id", r"C:\Apps\my.exe"]
    );
    assert_eq!(
        candidate_app_ids(None, None, r"C:\Windows\explorer.exe", &folders),
        vec![
            "Microsoft.Windows.Explorer",
            r"{F38BF404-1D43-42F2-9305-67DE0B28FC23}\explorer.exe",
            r"C:\Windows\explorer.exe",
        ]
    );
    assert_eq!(
        candidate_app_ids(Some("MSTeams_8wekyb3d8bbwe!MSTeams.Work"), None, "", &folders),
        vec!["MSTeams_8wekyb3d8bbwe!MSTeams.Work", "MSTeams_8wekyb3d8bbwe!MSTeams"]
    );
}

#[test]
fn dest_list_v6_parses_pinned_and_recent_entries_and_handles_truncation() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&6u32.to_le_bytes());
    buf.extend_from_slice(&2u32.to_le_bytes());
    buf.extend_from_slice(&1u32.to_le_bytes());
    buf.extend_from_slice(&[0u8; 20]);

    let push_entry = |out: &mut Vec<u8>, id: u64, access: f32, time: u64, pin: i32, name: &str| {
        let start = out.len();
        out.resize(start + 130, 0);
        out[start + 88..start + 96].copy_from_slice(&id.to_le_bytes());
        out[start + 96..start + 100].copy_from_slice(&access.to_bits().to_le_bytes());
        out[start + 100..start + 108].copy_from_slice(&time.to_le_bytes());
        out[start + 108..start + 112].copy_from_slice(&pin.to_le_bytes());
        let units: Vec<u16> = name.encode_utf16().collect();
        out[start + 128..start + 130].copy_from_slice(&(units.len() as u16).to_le_bytes());
        for u in units {
            out.extend_from_slice(&u.to_le_bytes());
        }
        out.extend_from_slice(&0u32.to_le_bytes());
    };

    push_entry(&mut buf, 0x10, 2.0, 100, -1, r"C:\Docs\recent.txt");
    push_entry(&mut buf, 0x20, 5.0, 50, 0, r"C:\Docs\pinned.txt");

    let parsed = parse_dest_list(&buf).expect("valid dest list");
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].entry_id, 0x10);
    assert_eq!(parsed[0].pin_position, -1);
    assert_eq!(parsed[0].label, r"C:\Docs\recent.txt");
    assert_eq!(parsed[1].entry_id, 0x20);
    assert_eq!(parsed[1].pin_position, 0);

    let (pinned, recent, frequent) = split_dest_entries(&parsed);
    assert_eq!(pinned.len(), 1);
    assert_eq!(pinned[0].entry_id, 0x20);
    assert_eq!(recent[0].entry_id, 0x10);
    assert_eq!(frequent[0].entry_id, 0x10);

    assert!(parse_dest_list(&[1, 2, 3]).is_none());
}

#[test]
fn dest_list_v3_skips_extra_property_block_for_web_documents() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&6u32.to_le_bytes());
    buf.extend_from_slice(&2u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&[0u8; 20]);

    let push_entry = |out: &mut Vec<u8>, id: u64, name: &str, extra_len: u32| {
        let start = out.len();
        out.resize(start + 130, 0);
        out[start + 88..start + 96].copy_from_slice(&id.to_le_bytes());
        out[start + 108..start + 112].copy_from_slice(&(-1i32).to_le_bytes());
        let units: Vec<u16> = name.encode_utf16().collect();
        out[start + 128..start + 130].copy_from_slice(&(units.len() as u16).to_le_bytes());
        for u in units {
            out.extend_from_slice(&u.to_le_bytes());
        }
        out.extend_from_slice(&extra_len.to_le_bytes());
        out.resize(out.len() + extra_len as usize, 0xAB);
    };

    push_entry(&mut buf, 0x11, "https://contoso.sharepoint.com/doc.docx", 24);
    push_entry(&mut buf, 0x22, r"C:\Docs\after.docx", 0);

    let parsed = parse_dest_list(&buf).expect("valid dest list with extra property block");
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].entry_id, 0x11);
    assert_eq!(parsed[1].entry_id, 0x22);
    assert_eq!(parsed[1].label, r"C:\Docs\after.docx");
}

#[test]
fn files_of_one_name_in_two_folders_are_both_listed() {
    let file = |target: Option<&str>| JumpItem {
        label: "index.html".into(),
        icon_location: None,
        icon_target: target.map(Into::into),
        icon_pidl: None,
        action: JumpAction::Pidl(vec![1]),
    };
    let recent = vec![file(Some("C:\\a\\index.html")), file(Some("C:\\b\\index.html")), file(Some("c:\\A\\index.html")), file(None)];
    let list = combine_sections(Vec::new(), false, Vec::new(), recent, Vec::new());
    assert_eq!(list.sections[0].items.len(), 2);
}

#[test]
fn a_package_path_never_leaves_its_folder() {
    assert!(stays_inside("Assets\\logo.png"));
    for bad in ["", "..\\x.png", "C:\\x.png", "\\\\host\\share\\x.png", "\\x.png"] {
        assert!(!stays_inside(bad), "{bad}");
    }
    assert_eq!(ms_appx_rel("ms-appx:///C:/x.png"), None);
    assert_eq!(resolve_ms_appdata("ms-appdata:///local///host/x.png", "C:\\L", "fam"), None);
}

#[test]
fn network_paths_are_not_waited_for() {
    assert!(!on_this_pc("\\\\server\\share\\a.docx") && !on_this_pc("//server/a"));
    assert!(on_this_pc("C:\\Windows\\explorer.exe") && on_this_pc("shell32.dll"));
}

#[test]
fn custom_destinations_known_category_splices_and_deduplicates() {
    let custom = vec![
        CustomCategory::Known(KnownCategory::Recent),
        CustomCategory::Tasks(vec![test_item("New private window", "-private-window")]),
    ];
    let pinned = vec![test_item("Pinned file", "a.txt")];
    let recent = vec![test_item("Pinned file", "a.txt"), test_item("Other file", "b.txt")];
    let list = combine_sections(custom, true, pinned, recent, Vec::new());
    assert_eq!(list.sections.len(), 3);
    assert_eq!(list.sections[0].title, "Pinned");
    assert_eq!(list.sections[1].title, "Recent");
    assert_eq!(list.sections[1].items.len(), 1);
    assert_eq!(list.sections[1].items[0].label, "Other file");
    assert_eq!(list.sections[2].title, "Tasks");
}

#[test]
fn tasks_are_preserved_even_when_recent_items_exceed_the_budget() {
    let recent: Vec<JumpItem> = (0..12).map(|i| test_item(&format!("Doc {i}"), &format!("{i}.txt"))).collect();
    let tasks = vec![
        test_item("New tab", "-new-tab"),
        test_item("New window", "-new-window"),
        test_item("Private", "-private-window"),
    ];
    let custom = vec![CustomCategory::Known(KnownCategory::Recent), CustomCategory::Tasks(tasks)];
    let list = combine_sections(custom, true, Vec::new(), recent, Vec::new());
    assert_eq!(list.sections.len(), 2);
    assert_eq!(list.sections[0].title, "Recent");
    assert_eq!(list.sections[1].title, "Tasks");
    assert_eq!(list.sections[1].items.len(), 3);
    let total: usize = list.sections.iter().map(|s| s.items.len()).sum();
    assert!(total <= MAX_TOTAL_ITEMS);
}

#[test]
fn custom_destinations_hides_automatic_recent_unless_requested() {
    let recent = vec![test_item("Recent item", "")];
    let tasks = vec![test_item("Open task", "t")];
    let with_custom = combine_sections(vec![CustomCategory::Tasks(tasks)], true, Vec::new(), recent.clone(), Vec::new());
    assert_eq!(with_custom.sections.len(), 1);
    assert_eq!(with_custom.sections[0].title, "Tasks");

    let auto_only = combine_sections(Vec::new(), false, Vec::new(), recent, Vec::new());
    assert_eq!(auto_only.sections.len(), 1);
    assert_eq!(auto_only.sections[0].title, "Recent");
}

#[test]
fn headerless_custom_category_keeps_empty_title_and_custom_items() {
    let presence: Vec<JumpItem> = (0..8).map(|i| test_item(&format!("Status {i}"), &format!("--status-{i}"))).collect();
    let up_next = vec![test_item("Meeting", "meet")];
    let tasks = vec![test_item("New chat", "chat"), test_item("Settings", "settings")];
    let custom = vec![
        CustomCategory::Named { title: " ".into(), items: presence },
        CustomCategory::Named { title: "Up next".into(), items: up_next },
        CustomCategory::Named { title: "Tasks".into(), items: tasks },
    ];
    let list = combine_sections(custom, true, Vec::new(), Vec::new(), Vec::new());
    assert_eq!(list.sections.len(), 3);
    assert_eq!(list.sections[0].title, "");
    assert_eq!(list.sections[0].items.len(), 8);
    assert_eq!(list.sections[1].title, "Up next");
    assert_eq!(list.sections[1].items.len(), 1);
    assert_eq!(list.sections[2].title, "Tasks");
    assert_eq!(list.sections[2].items.len(), 2);
}

#[test]
fn raw_protocol_uris_are_recognized_and_filtered() {
    assert!(is_raw_uri("slack://channel/?id=C12345"));
    assert!(is_raw_uri("https://example.com/path"));
    assert!(is_raw_uri("tel:4442727"));
    assert!(is_raw_uri("ms-settings:display"));
    assert!(is_raw_uri("knownfolder:{754AC886-DF64-4CBA-86B5-F7FBF4FBCEF5}"));
    assert!(is_raw_uri("::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"));
    assert!(!is_raw_uri("Open new window"));
    assert!(!is_raw_uri("Meeting 15:30"));
    assert!(!is_raw_uri(r"C:\Docs\notes.txt"));
    assert!(!is_raw_uri("http: not a scheme slash"));
}

#[test]
fn path_labels_are_shortened_to_their_file_or_folder_name() {
    assert_eq!(clean_item_label(r"C:\Users\name\Desktop\sv.xml"), "sv.xml");
    assert_eq!(clean_item_label(r"C:\Projects\MyFolder\"), "MyFolder");
    assert_eq!(clean_item_label(r"\\server\share\notes.txt"), "notes.txt");
    assert_eq!(clean_item_label(r"C:\"), r"C:\");
    assert_eq!(clean_item_label("Open new private window"), "Open new private window");
}

#[test]
fn uwp_logo_uris_resolve_and_expand_scale_variants() {
    assert_eq!(
        resolve_ms_appdata("ms-appdata:///local/JumpList/New%20Chat.png", r"C:\Local", "Pkg_abc"),
        Some(PathBuf::from(r"C:\Local\Packages\Pkg_abc\LocalState\JumpList\New Chat.png"))
    );
    assert_eq!(resolve_ms_appdata("ms-appdata:///local/../secret.png", r"C:\Local", "Pkg_abc"), None);
    assert_eq!(ms_appx_rel("ms-appx:///Design/Assets/NewCall.png"), Some(r"Design\Assets\NewCall.png".to_string()));
    assert_eq!(ms_appx_rel("ms-appx://host/Assets/NewCall.png"), Some(r"Assets\NewCall.png".to_string()));
    let cands = scaled_asset_candidates(Path::new(r"C:\Pkg\NewCall.png"));
    assert_eq!(cands[0], PathBuf::from(r"C:\Pkg\NewCall.png"));
    assert_eq!(cands[1], PathBuf::from(r"C:\Pkg\NewCall.scale-200.png"));
}

#[test]
fn custom_destinations_parses_known_category_and_rejects_bad_version_or_oversized() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&2u32.to_le_bytes()); // version
    bytes.extend_from_slice(&1u32.to_le_bytes()); // 1 category
    bytes.extend_from_slice(&0u32.to_le_bytes()); // reserved
    bytes.extend_from_slice(&1u32.to_le_bytes()); // cat_type: Known
    bytes.extend_from_slice(&2u32.to_le_bytes()); // Recent
    bytes.extend_from_slice(&CUSTOM_FOOTER.to_le_bytes());
    assert_eq!(parse_custom_destinations(&bytes), Some(vec![CustomCategory::Known(KnownCategory::Recent)]));

    bytes[0] = 99;
    assert_eq!(parse_custom_destinations(&bytes), None);

    let oversized = vec![0u8; MAX_FILE_BYTES as usize + 1];
    assert_eq!(parse_custom_destinations(&oversized), None);
}

/// Live check on this PC (run with --ignored): verifies IApplicationDocumentLists,
/// Explorer, Firefox, and WhatsApp Jump Lists without printing personal paths or titles.
#[test]
#[ignore]
fn live_windows_jump_lists_parse_cleanly() {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let deadline = Instant::now() + Duration::from_secs(2);
    let doc_exp_recent = query_doc_list("Microsoft.Windows.Explorer", ADLT_RECENT, deadline).len();
    let doc_exp_freq = query_doc_list("Microsoft.Windows.Explorer", ADLT_FREQUENT, deadline).len();
    println!("IApplicationDocumentLists explorer: recent={doc_exp_recent}, frequent={doc_exp_freq}");

    let explorer_win = TaskWindow {
        hwnd: 1,
        title: String::new(),
        aumid: Some("Microsoft.Windows.Explorer".into()),
        exe: r"C:\Windows\explorer.exe".into(),
    };
    let jl = load_for_group(Some(&explorer_win), None);
    let exp_items: usize = jl.sections.iter().map(|s| s.items.len()).sum();
    println!("explorer: sections={}, items={}", jl.sections.len(), exp_items);
    assert!(exp_items > 0, "Explorer should have Jump List items");

    let ff_win = TaskWindow {
        hwnd: 2,
        title: String::new(),
        aumid: Some("308046B0AF4A39CB".into()),
        exe: String::new(),
    };
    let ff = load_for_group(Some(&ff_win), None);
    let ff_items: usize = ff.sections.iter().map(|s| s.items.len()).sum();
    println!("firefox: sections={}, items={}", ff.sections.len(), ff_items);

    let wa_win = TaskWindow {
        hwnd: 3,
        title: String::new(),
        aumid: Some("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App".into()),
        exe: String::new(),
    };
    let wa = load_for_group(Some(&wa_win), None);
    let wa_items: Vec<&JumpItem> = wa.sections.iter().flat_map(|s| s.items.iter()).collect();
    let wa_uwp = wa_items.iter().filter(|it| matches!(it.action, JumpAction::Uwp { .. })).count();
    let wa_icons = wa_items.iter().filter(|it| it.icon_location.is_some()).count();
    println!("whatsapp: sections={}, items={}, uwp={}, icons={}", wa.sections.len(), wa_items.len(), wa_uwp, wa_icons);

    let teams_win = TaskWindow {
        hwnd: 4,
        title: String::new(),
        aumid: Some("MSTeams_8wekyb3d8bbwe!MSTeams.Work".into()),
        exe: String::new(),
    };
    let teams = load_for_group(Some(&teams_win), None);
    let teams_items: usize = teams.sections.iter().map(|s| s.items.len()).sum();
    println!("teams: sections={}, items={}", teams.sections.len(), teams_items);
}

/// Audits every Jump List file on this PC (run with --ignored): counts only,
/// never prints personal titles or paths.
#[test]
#[ignore]
fn live_all_jump_lists_have_clean_labels() {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let Some(appdata) = std::env::var_os("APPDATA") else { return };
    let recent = PathBuf::from(appdata).join(r"Microsoft\Windows\Recent");
    let custom_dir = recent.join("CustomDestinations");
    let auto_dir = recent.join("AutomaticDestinations");

    let mut hashes = std::collections::HashSet::<String>::new();
    for (dir, ext) in [(&custom_dir, ".customDestinations-ms"), (&auto_dir, ".automaticDestinations-ms")] {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                if let Some(name) = e.file_name().to_str()
                    && let Some(h) = name.strip_suffix(ext)
                {
                    hashes.insert(h.to_string());
                }
            }
        }
    }

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut total_items = 0usize;
    let mut bad_uri = 0usize;
    let mut bad_path = 0usize;
    for h in &hashes {
        let c = custom_dir.join(format!("{h}.customDestinations-ms"));
        let a = auto_dir.join(format!("{h}.automaticDestinations-ms"));
        let has_custom = c.is_file();
        let custom = if has_custom && within_size_cap(&c) {
            std::fs::read(&c).ok().and_then(|b| parse_custom_destinations(&b)).unwrap_or_default()
        } else {
            Vec::new()
        };
        let (pinned, rec, freq) = if a.is_file() && within_size_cap(&a) {
            read_automatic_destinations(&a, true, true, deadline).unwrap_or_default()
        } else {
            (Vec::new(), Vec::new(), Vec::new())
        };
        let jl = combine_sections(custom, has_custom, pinned, rec, freq);
        for sec in jl.sections {
            for it in sec.items {
                total_items += 1;
                if is_raw_uri(&it.label) {
                    bad_uri += 1;
                }
                let b = it.label.as_bytes();
                let drive = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/');
                if drive || it.label.starts_with(r"\\") {
                    bad_path += 1;
                }
            }
        }
    }
    println!("audited {} apps, {} total items: bad_uri={}, bad_path={}", hashes.len(), total_items, bad_uri, bad_path);
    assert_eq!(bad_uri, 0, "no raw URIs or knownfolder/CLSID labels");
    assert_eq!(bad_path, 0, "no full filesystem paths in labels");
}
