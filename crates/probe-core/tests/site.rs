//! Guards the landing page: every translated key exists in PT and ES, images exist and have alt text.

use std::path::PathBuf;

fn site_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../site")
}

fn site(file: &str) -> String {
    let path = site_dir().join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn keys(html: &str) -> Vec<String> {
    html.split("data-i18n=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_landing_key_is_translated_to_portuguese_and_spanish() {
    let (html, js) = (site("index.html"), site("site.js"));
    let pt = js.find("  pt: {").expect("pt block");
    let es = js.find("  es: {").expect("es block");
    let (pt_block, es_block) = (&js[pt..es], &js[es..]);
    let all = keys(&html);
    assert!(all.len() >= 10);
    for key in &all {
        assert!(pt_block.contains(&format!("{key}:")), "pt missing {key}");
        assert!(es_block.contains(&format!("{key}:")), "es missing {key}");
    }
}

#[test]
fn images_exist_and_every_image_has_alt_text() {
    let html = site("index.html");
    for tag in html.split("<img ").skip(1) {
        let tag = tag.split('>').next().expect("tag");
        assert!(
            tag.contains("alt=\"") && !tag.contains("alt=\"\""),
            "img without alt: {tag}"
        );
        let src = tag
            .split("src=\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .expect("src");
        assert!(site_dir().join(src).exists(), "{src}");
    }
    assert!(site_dir().join("og.png").exists());
}

#[test]
fn motion_respects_reduced_motion() {
    assert!(site("site.css").contains("prefers-reduced-motion"));
    assert!(site("site.js").contains("prefers-reduced-motion"));
}
