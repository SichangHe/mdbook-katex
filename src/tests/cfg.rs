use super::*;
use std::str::FromStr;

fn cfg_from(toml: &str) -> KatexConfig {
    let book_cfg = mdbook_preprocessor::config::Config::from_str(toml).unwrap();
    get_config(&book_cfg).unwrap()
}

#[test]
fn test_get_config_missing_section_uses_default() {
    let cfg = cfg_from("[book]\ntitle = \"t\"\n");
    assert_eq!(cfg.output, "html");
    assert!(cfg.pre_render);
    assert_eq!(cfg.inline_delimiter.left, "$");
    assert_eq!(cfg.block_delimiter.right, "$$");
}

#[test]
fn test_get_config_reads_kebab_case_options() {
    let cfg = cfg_from(
        r#"
[preprocessor.katex]
no-css = true
include-src = true
max-expand = 5
pre-render = false
inline-delimiter = { left = "\\(", right = "\\)" }
"#,
    );
    assert!(cfg.no_css);
    assert!(cfg.include_src);
    assert_eq!(cfg.max_expand, 5);
    assert!(!cfg.pre_render);
    assert_eq!(cfg.inline_delimiter.left, "\\(");
    assert_eq!(cfg.inline_delimiter.right, "\\)");
    // Unspecified fields keep defaults.
    assert_eq!(cfg.block_delimiter.left, "$$");
}

#[test]
fn test_get_config_invalid_falls_back_to_default() {
    let cfg = cfg_from("[preprocessor.katex]\nmax-expand = \"not a number\"\n");
    assert_eq!(cfg.max_expand, 1000);
}

#[test]
fn test_build_extra_opts_copies_fields() {
    let cfg = KatexConfig {
        include_src: true,
        ..KatexConfig::default()
    };
    let extra = cfg.build_extra_opts();
    assert!(extra.include_src);
    assert_eq!(extra.inline_delimiter.left, "$");
    assert_eq!(extra.block_delimiter.left, "$$");
}

#[test]
fn test_delimiter_match_left() {
    let d = Delimiter {
        left: "\\[".into(),
        right: "\\]".into(),
    };
    assert_eq!(d.first(), b'\\');
    assert!(d.match_left(b"\\[x"));
    assert!(d.match_left(b"\\["));
    assert!(!d.match_left(b"\\"));
    assert!(!d.match_left(b"\\(x"));
}
