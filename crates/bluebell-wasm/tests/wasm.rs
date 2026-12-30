//! wasm-bindgen-test suite for `bluebell-wasm`.
//!
//! Run with `wasm-pack test --node crates/bluebell-wasm` (or from inside the
//! crate directory: `wasm-pack test --node`).

use js_sys::{Object, Reflect};
use wasm_bindgen::{JsError, JsValue};
use wasm_bindgen_test::*;

const ACT_TEXT: &str =
    "PREAMBLE\n\n  some preamble text\n\nBODY\n\nSEC 1. - Heading\n\n  Some content.\n";
const FRBR_URI: &str = "/akn/za/act/2022/1";

#[wasm_bindgen_test]
fn preserves_inline_attributes_and_nested_bold() {
    let xml = bluebell_wasm::parse_to_xml(
        "{{remark{type translation} ****Notice**s**\n{{ref.local{href #sec_1} section 1}}}}",
        "line",
        FRBR_URI,
        None,
        None,
    )
    .expect("attributed inline markup should parse");
    assert!(
        xml.contains(r##"<remark status="editorial" type="translation"><b><b>Notice</b>s</b><br/><ref class="local" eId="p_1__ref_1" href="#sec_1">section 1</ref></remark>"##),
        "{xml}"
    );
}

#[wasm_bindgen_test]
fn parses_fillin_fields_with_empty_and_mixed_content() {
    let xml = bluebell_wasm::parse_to_xml(
        "{{fillin}}{{fillin{width 3em}}} {{fillin Name}} {{fillin{width 8em} **Name**}}",
        "line",
        FRBR_URI,
        None,
        None,
    )
    .expect("fillin examples should parse");
    assert!(xml.contains(r#"<fillIn eId="p_1__fillIn_1"/>"#), "{xml}");
    assert!(
        xml.contains(r#"<fillIn eId="p_1__fillIn_2" width="3em"/>"#),
        "{xml}"
    );
    assert!(
        xml.contains(r#"<fillIn eId="p_1__fillIn_3">Name</fillIn>"#),
        "{xml}"
    );
    assert!(
        xml.contains(r#"<fillIn eId="p_1__fillIn_4" width="8em"><b>Name</b></fillIn>"#),
        "{xml}"
    );
}

#[wasm_bindgen_test]
fn preserves_fillin_shared_fixtures() {
    for (text, root) in [
        (include_str!("../../../tests/fillin/empty.txt"), "line"),
        (include_str!("../../../tests/fillin/mixed.txt"), "line"),
        (include_str!("../../../tests/fillin/literals.txt"), "line"),
        (include_str!("../../../tests/fillin/form.txt"), "statement"),
    ] {
        let xml = bluebell_wasm::parse_to_xml(text, root, FRBR_URI, None, None)
            .expect("shared fillin fixtures should parse");
        assert!(xml.contains("<fillIn"), "{xml}");
        assert!(!xml.contains("<fillin"), "{xml}");
        if text.contains("fillinName") {
            assert!(
                xml.contains("{{FILLIN}} {{FILLIN Name}} {{fillIn Name}}"),
                "{xml}"
            );
            assert!(xml.contains("{{fillin}}"), "{xml}");
            assert!(xml.contains("literal {{fillin}} and **stars**"), "{xml}");
            assert!(
                xml.contains(r#"<fillIn eId="p_1__fillIn_2">Name</fillIn>"#),
                "{xml}"
            );
            assert_eq!(xml.matches("<fillIn").count(), 6, "{xml}");
        }
        if text.contains("calc(") {
            assert!(xml.contains(r#"width="calc(100% - 2ch)""#), "{xml}");
            assert!(xml.contains("<b>Label <fillIn"), "{xml}");
        }
    }
}

#[wasm_bindgen_test]
fn parses_a_small_act() {
    let xml = bluebell_wasm::parse_to_xml(ACT_TEXT, "act", FRBR_URI, None, None)
        .expect("a minimal act should parse successfully");

    assert!(
        xml.starts_with("<akomaNtoso"),
        "expected output to start with <akomaNtoso, got: {xml}"
    );
    assert!(
        xml.contains(r#"<FRBRuri value="/akn/za/act/2022/1"/>"#),
        "expected output to contain the FRBR URI, got: {xml}"
    );
    assert!(
        xml.contains("<section eId=\"sec_1\">"),
        "expected output to contain the parsed section, got: {xml}"
    );
    assert!(
        xml.contains("<heading>Heading</heading>"),
        "expected output to contain the parsed heading, got: {xml}"
    );
}

#[wasm_bindgen_test]
fn accepts_an_empty_eid_prefix_argument() {
    let xml = bluebell_wasm::parse_to_xml(ACT_TEXT, "act", FRBR_URI, Some(String::new()), None)
        .expect("an empty eid_prefix should preserve the Python-compatible call signature");

    assert!(
        xml.contains("<section eId=\"sec_1\">"),
        "expected output to contain the parsed section, got: {xml}"
    );
}

#[wasm_bindgen_test]
fn accepts_a_non_empty_eid_prefix_argument() {
    let xml =
        bluebell_wasm::parse_to_xml(ACT_TEXT, "act", FRBR_URI, Some("pref".to_string()), None)
            .expect("a non-empty eid_prefix should parse successfully");

    assert!(
        xml.contains("<section eId=\"pref__sec_1\">"),
        "expected output to contain the prefixed section eId, got: {xml}"
    );
    assert!(
        xml.contains("<p eId=\"pref__sec_1__p_1\">Some content.</p>"),
        "expected output to contain prefixed descendant eIds, got: {xml}"
    );
}

#[wasm_bindgen_test]
fn parses_a_hierarchy_fragment_root() {
    let xml = bluebell_wasm::parse_to_xml(
        "SEC 1. - Heading\n  Some content.",
        "hier_element_block",
        FRBR_URI,
        None,
        None,
    )
    .expect("a hierarchy fragment should parse successfully");

    assert!(
        xml.starts_with("<section"),
        "expected a fragment root, got: {xml}"
    );
    assert!(
        !xml.contains("<akomaNtoso"),
        "fragment roots should not be wrapped in akomaNtoso, got: {xml}"
    );
    assert!(
        xml.contains("<p eId=\"sec_1__p_1\">Some content.</p>"),
        "expected fragment descendant eIds, got: {xml}"
    );
}

#[wasm_bindgen_test]
fn parses_an_attachment_fragment_root_with_meta() {
    let xml = bluebell_wasm::parse_to_xml(
        "SCHEDULE Schedule\n  text",
        "attachment",
        FRBR_URI,
        None,
        None,
    )
    .expect("an attachment fragment should parse successfully");

    assert!(
        xml.starts_with("<attachment"),
        "expected an attachment fragment root, got: {xml}"
    );
    assert!(
        xml.contains(r#"<FRBRthis value="/akn/za/act/2022/1/!schedule_1"/>"#),
        "expected generated attachment metadata, got: {xml}"
    );
    assert!(
        xml.contains("FRBRalias")
            && xml.contains(r#"name="title""#)
            && xml.contains(r#"value="Schedule""#),
        "expected generated attachment title metadata, got: {xml}"
    );
}

#[wasm_bindgen_test]
fn accepts_custom_metadata_source_for_document_roots() {
    let xml = bluebell_wasm::parse_to_xml(ACT_TEXT, "act", FRBR_URI, None, Some(indigo_source()))
        .expect("a custom source should parse successfully");

    assert!(
        xml.contains(r##"<identification source="#Indigo-Platform">"##),
        "expected custom identification source, got: {xml}"
    );
    assert!(
        xml.contains(r##"<references source="#Indigo-Platform">"##),
        "expected custom references source, got: {xml}"
    );
    assert!(
        xml.contains(r#"<TLCOrganization eId="Indigo-Platform" href="https://example.org" showAs="Indigo Platform"/>"#),
        "expected custom TLCOrganization, got: {xml}"
    );
}

#[wasm_bindgen_test]
fn accepts_custom_metadata_source_for_attachment_fragments() {
    let xml = bluebell_wasm::parse_to_xml(
        "SCHEDULE Schedule\n  text",
        "attachment",
        FRBR_URI,
        None,
        Some(indigo_source()),
    )
    .expect("an attachment fragment should parse successfully");

    assert!(
        xml.starts_with("<attachment"),
        "expected an attachment fragment root, got: {xml}"
    );
    assert!(
        xml.contains(r##"<identification source="#Indigo-Platform">"##),
        "expected custom attachment identification source, got: {xml}"
    );
    assert!(
        !xml.contains(r##"<references source="#Indigo-Platform">"##),
        "attachment component metadata should not add top-level references, got: {xml}"
    );
}

#[wasm_bindgen_test]
fn rejects_an_unsupported_root() {
    let err = bluebell_wasm::parse_to_xml(ACT_TEXT, "not-a-real-root", FRBR_URI, None, None)
        .expect_err("an unrecognised root should raise an error");

    let message = js_error_message(err);
    assert!(
        message.contains("unsupported Bluebell root"),
        "expected an unsupported-root message, got: {message}"
    );
    assert!(
        message.contains("not-a-real-root"),
        "expected the message to name the bad root, got: {message}"
    );
}

// This exercises the other reachable error path in `parse_to_akn_xml`:
// `XmlError::FrbrUri`. The Bluebell grammar itself is intentionally lenient
// (mirroring the Python PEG grammar) and treats almost any text as valid
// fallback block content, so a `ParseError::Pest` failure is not reachable
// through realistic top-level document input; the invalid-FRBR-URI and
// unsupported-root cases above and below are the errors JS callers will
// actually encounter in practice.
#[wasm_bindgen_test]
fn rejects_an_invalid_frbr_uri() {
    let err = bluebell_wasm::parse_to_xml(ACT_TEXT, "act", "not a valid frbr uri", None, None)
        .expect_err("an invalid FRBR URI should raise an error");

    let message = js_error_message(err);
    assert!(
        message.contains("Invalid FRBR URI"),
        "expected an invalid-FRBR-URI message, got: {message}"
    );
}

#[wasm_bindgen_test]
fn reports_the_crate_version() {
    let version = bluebell_wasm::version();
    assert_eq!(version, env!("CARGO_PKG_VERSION"));
}

fn js_error_message(err: JsError) -> String {
    js_sys::Error::from(JsValue::from(err)).message().into()
}

fn indigo_source() -> JsValue {
    let source = Object::new();
    Reflect::set(
        &source,
        &JsValue::from_str("showAs"),
        &JsValue::from_str("Indigo Platform"),
    )
    .unwrap();
    Reflect::set(
        &source,
        &JsValue::from_str("eid"),
        &JsValue::from_str("Indigo-Platform"),
    )
    .unwrap();
    Reflect::set(
        &source,
        &JsValue::from_str("href"),
        &JsValue::from_str("https://example.org"),
    )
    .unwrap();
    source.into()
}
