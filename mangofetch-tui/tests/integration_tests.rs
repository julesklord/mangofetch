use mangofetch_cli_common::formatting::{format_bytes, format_duration, truncate_text};
use mangofetch_cli_common::output::{
    format_about_info, format_about_roadmap, format_batch_summary, format_info_card,
    format_queue_list,
};
use mangofetch_cli_common::reporter::{
    normalize_phase_label, BrutalistTheme, CliTheme, PlainTheme,
};
use mangofetch_cli_common::{build_theme, AppMeta};
use std::sync::Arc;

#[test]
fn formatting_helpers_handle_units_and_multibyte_text() {
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(1024), "1.0 KB");
    assert_eq!(format_bytes(1_048_576), "1.0 MB");

    assert_eq!(format_duration(30), "30s");
    assert_eq!(format_duration(90), "1m 30s");
    assert_eq!(format_duration(3661), "1h 1m");

    assert_eq!(truncate_text("Café 🚀 acción muy larga", 10), "Café 🚀 ...");
    assert_eq!(truncate_text("Short", 10), "Short");
}

#[test]
fn themes_and_about_output_reflect_app_metadata() {
    let zen = build_theme("zen", false);
    assert_eq!(zen.color_success(), "");
    assert!(!zen.supports_unicode());

    let meta = AppMeta {
        version: env!("CARGO_PKG_VERSION"),
        author: "TropicalDev",
        repository: "https://github.com/julesklord/mangofetch",
    };
    let about = format_about_info(meta.version, meta.author, meta.repository, &zen);
    assert!(about.contains(env!("CARGO_PKG_VERSION")));
    assert!(about.contains("https://github.com/julesklord/mangofetch"));

    let roadmap = format_about_roadmap(&zen);
    assert!(roadmap.contains("mangofetch-cli-common"));
}

#[test]
fn output_cards_and_reporter_helpers_render_cleanly() {
    let brutalist: Arc<dyn CliTheme> = Arc::new(BrutalistTheme::new(true));
    let card = format_info_card("Demo", "Author", "youtube", Some(90.0), "Video", &brutalist);
    assert!(card.contains("Demo"));
    assert!(card.contains("1m 30s"));

    let queue = format_queue_list(
        vec![(
            1,
            truncate_text("Café 🚀 acción muy larga", 12),
            "youtube".to_string(),
            "Complete".to_string(),
            String::new(),
        )],
        &brutalist,
    );
    assert!(queue.contains("#1"));
    assert!(queue.contains("Complete"));

    let summary = format_batch_summary(4, 3, 1, &brutalist);
    assert!(summary.contains("Total:   4"));
    assert!(summary.contains("Failed:  1"));

    assert_eq!(normalize_phase_label("Downloading media"), "Downloading");

    let plain = PlainTheme::new(false);
    assert_eq!(
        plain.format_complete("Track", None, None),
        "COMPLETE: Track"
    );
}
