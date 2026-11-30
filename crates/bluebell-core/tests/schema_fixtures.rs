use std::fs;
use std::path::Path;
use std::process::Command;

use bluebell_core::{parse, parse_to_akn_xml, parse_to_xml, DocumentRoot};
use libxml::parser::Parser;
use libxml::schemas::{SchemaParserContext, SchemaValidationContext};

mod support;
use support::{python_path, repo_path, unparse};

#[test]
fn fillin_mixed_content_is_schema_valid_and_roundtrips() {
    let source = fs::read_to_string(repo_path("tests/fillin/form.txt")).unwrap();
    let xml = parse_to_akn_xml(&source, DocumentRoot::Statement, "/akn/za/statement/2022/1")
        .expect("Rust failed to parse fillin form");
    assert_schema_valid(&xml, "fillin form");
    let text = unparse(&xml).expect("XSLT failed to unparse fillin form");
    let reparsed = parse_to_akn_xml(&text, DocumentRoot::Statement, "/akn/za/statement/2022/1")
        .expect("Rust failed to reparse fillin form");
    assert_eq!(xml, reparsed);

    // The shared XML fixture includes text/tails, whitespace-only content and nested fields.
    let fragment = fs::read_to_string(repo_path("tests/fillin/mixed.xml")).unwrap();
    let text = unparse(&fragment).expect("XSLT failed to unparse fillin XML");
    let parsed = parse_to_xml(&text, DocumentRoot::Line).unwrap();
    let canonicalize = |xml: &str| {
        Parser::default()
            .parse_string(xml)
            .unwrap()
            .canonicalize(Default::default(), None)
            .unwrap()
    };
    assert_eq!(canonicalize(&fragment), canonicalize(&parsed));
    let canonical_text = unparse(&parsed).unwrap();
    assert_eq!(
        parsed,
        parse_to_xml(&canonical_text, DocumentRoot::Line).unwrap()
    );
}

#[test]
fn proviso_xslt_unparses_and_reparses() {
    let source = "PROVISO 1 - Savings\n\n  This rule applies.\n\n";
    let xml = parse_to_xml(source, DocumentRoot::HierElementBlock)
        .expect("Rust failed to parse PROVISO");

    let unparsed = unparse(&xml).expect("XSLT failed to unparse PROVISO");
    assert_eq!(unparsed, source);

    let reparsed = parse_to_xml(&unparsed, DocumentRoot::HierElementBlock)
        .expect("Rust failed to reparse unparsed PROVISO");
    assert_eq!(reparsed, xml);
}

#[test]
fn structure_marker_attributes_are_schema_valid_and_roundtrip() {
    let source = "PREFACE\nLONGTITLE.longtitle{status editorial} Long title\n\nBODY\nSEC.section{status editorial} 1\n  SUBHEADING.subheading{status editorial} Structure attributes\n\n  ITEMS\n    ITEM.item{status editorial} (a)\n      item text\n\n  BULLETS\n    *.bullet{value 3} bullet text\n\n  TABLE\n    TR.row{status editorial}\n      TC\n        cell text\n\n  note ref {{FOOTNOTE 1}}\n\n  FOOTNOTE.note{placement bottom|status editorial} 1\n    note text";
    let xml = parse_to_akn_xml(source, DocumentRoot::Act, "/akn/za/act/2022/1")
        .expect("Rust failed to parse structure attributes");
    assert_schema_valid(&xml, "structure marker attributes");

    let unparsed = unparse(&xml).expect("XSLT failed to unparse structure attributes");
    for marker in [
        "SEC.section{status editorial}",
        "SUBHEADING.subheading{status editorial}",
        "LONGTITLE.longtitle{status editorial}",
        "ITEM.item{status editorial}",
        "*.bullet{value 3}",
        "TR.row{status editorial}",
        "FOOTNOTE.note{status editorial}",
    ] {
        assert!(unparsed.contains(marker), "missing {marker:?} in:\n{unparsed}");
    }

    let reparsed = parse_to_akn_xml(&unparsed, DocumentRoot::Act, "/akn/za/act/2022/1")
        .expect("Rust failed to reparse structure attributes");
    assert_schema_valid(&reparsed, "reparsed structure marker attributes");
}

#[test]
fn roundtrip_text_fixtures_emit_schema_valid_akn() {
    let fixtures = [
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/act-attributes.txt",
        ),
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/act-empty.txt",
        ),
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/act-escapes.txt",
        ),
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/act-footnotes.txt",
        ),
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/act.txt",
        ),
        (
            DocumentRoot::DebateReport,
            "/akn/za/debateReport/2022/1",
            "tests/roundtrip/debate-report.txt",
        ),
        (
            DocumentRoot::Statement,
            "/akn/za/statement/2022/1",
            "tests/roundtrip/eids.txt",
        ),
        (
            DocumentRoot::Debate,
            "/akn/za/debate/2022/1",
            "tests/roundtrip/hansard.txt",
        ),
        (
            DocumentRoot::Judgment,
            "/akn/za/judgment/2022/1",
            "tests/roundtrip/judgment-attachments.txt",
        ),
        (
            DocumentRoot::Judgment,
            "/akn/za/judgment/2022/1",
            "tests/roundtrip/judgment.txt",
        ),
        (
            DocumentRoot::Statement,
            "/akn/za/statement/2022/1",
            "tests/roundtrip/nested_attachments.txt",
        ),
    ];

    for (root, frbr_uri, path) in fixtures {
        let text = fs::read_to_string(repo_path(path))
            .unwrap_or_else(|err| panic!("failed to read {path}: {err}"));
        let xml = parse_to_akn_xml(&text, root, frbr_uri)
            .unwrap_or_else(|err| panic!("failed to parse {path}: {err}"));
        assert_schema_valid(&xml, path);
        let unparsed =
            unparse(&xml).unwrap_or_else(|err| panic!("failed to unparse {path}: {err}"));
        parse(&unparsed, root)
            .unwrap_or_else(|err| panic!("failed to parse Rust-unparsed XML for {path}: {err}"));
    }
}

#[test]
fn xml_fixtures_xslt_unparse_back_to_schema_valid_akn() {
    let fixtures = [
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/attribs.xml",
        ),
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/eids_basic.xml",
        ),
        (
            DocumentRoot::DebateReport,
            "/akn/za/debateReport/2022/1",
            "tests/roundtrip/eids_debatereport.xml",
        ),
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/eids_edge.xml",
        ),
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/escapes.xml",
        ),
        (
            DocumentRoot::Act,
            "/akn/za/act/2022/1",
            "tests/roundtrip/nested_attachments.xml",
        ),
    ];

    for (root, frbr_uri, path) in fixtures {
        let xml = fs::read_to_string(repo_path(path))
            .unwrap_or_else(|err| panic!("failed to read {path}: {err}"));
        let text = unparse(&xml).unwrap_or_else(|err| panic!("failed to unparse {path}: {err}"));
        parse(&text, root)
            .unwrap_or_else(|err| panic!("failed to parse XSLT unparse for {path}: {err}"));
        let regenerated = parse_to_akn_xml(&text, root, frbr_uri)
            .unwrap_or_else(|err| panic!("failed to regenerate {path}: {err}"));
        assert_schema_valid(&regenerated, path);
    }
}

#[test]
fn xslt_unparse_matches_python_unparse() {
    let fixtures = [
        "tests/roundtrip/attribs.xml",
        "tests/roundtrip/eids_basic.xml",
        "tests/roundtrip/eids_debatereport.xml",
        "tests/roundtrip/eids_edge.xml",
        "tests/roundtrip/escapes.xml",
        "tests/roundtrip/nested_attachments.xml",
    ];

    for path in fixtures {
        let xml = fs::read_to_string(repo_path(path))
            .unwrap_or_else(|err| panic!("failed to read {path}: {err}"));
        let rust_text =
            unparse(&xml).unwrap_or_else(|err| panic!("failed to unparse {path}: {err}"));
        let python_text = python_unparse(&xml, path);
        assert_eq!(python_text, rust_text, "XSLT unparse mismatch for {path}");
    }
}

fn assert_schema_valid(xml: &str, label: &str) {
    let parser = Parser::default();
    let doc = parser
        .parse_string(xml)
        .unwrap_or_else(|err| panic!("{label} failed XML parsing before schema validation: {err}"));

    let schema_path = repo_path("crates/bluebell-core/schemas/akomantoso30-lenient.xsd");
    let mut schema_parser = SchemaParserContext::from_file(
        schema_path
            .to_str()
            .expect("schema path should be valid UTF-8"),
    );
    let mut validation = SchemaValidationContext::from_parser(&mut schema_parser)
        .unwrap_or_else(|errors| panic!("failed to parse lenient AKN schema: {errors:?}"));

    validation
        .validate_document(&doc)
        .unwrap_or_else(|errors| panic!("{label} failed schema validation: {errors:?}"));
}

fn python_unparse(xml: &str, label: &str) -> String {
    let dir = tempfile_dir();
    fs::create_dir_all(dir).expect("failed to create temp dir");
    let xml_path = dir.join("unparse.xml");
    fs::write(&xml_path, xml).expect("failed to write temp xml");
    let script = format!(
        "from pathlib import Path\nfrom bluebell.parser import AkomaNtosoParser\nfrom cobalt import FrbrUri\np=AkomaNtosoParser(FrbrUri.parse('/akn/za/act/2022/1'))\nprint(p.unparse(Path({xml:?}).read_bytes()), end='')\n",
        xml = xml_path.display().to_string()
    );
    let output = Command::new(python())
        .arg("-c")
        .arg(script)
        .env("PYTHONPATH", python_path())
        .output()
        .unwrap_or_else(|err| panic!("failed to run python unparse for {label}: {err}"));
    assert!(
        output.status.success(),
        "{label} failed python unparse:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("python unparse emitted non-UTF-8 output")
}

fn python() -> &'static str {
    "python"
}

fn tempfile_dir() -> &'static Path {
    Path::new("/tmp/bluebell-rs-schema-fixture")
}
