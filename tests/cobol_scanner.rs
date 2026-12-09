use tokensave_large_treesitters::cobol;
use tokensave_large_treesitters::tree_sitter::Parser;

fn cobol_parser() -> Parser {
    let mut parser = Parser::new();
    parser
        .set_language(&cobol::LANGUAGE.into())
        .expect("COBOL language loads");
    parser
}

#[test]
fn cobol_comment_entry_with_author_and_divisions_parses() {
    let mut parser = cobol_parser();
    let source = concat!(
        "       IDENTIFICATION DIVISION.\n",
        "       PROGRAM-ID. DEMO.\n",
        "       AUTHOR.\n",
        "           THIS COMMENT ENTRY LINE IS LONGER THAN AUTHOR.\n",
        "       DATE-WRITTEN. 2026-12-09.\n",
        "       ENVIRONMENT DIVISION.\n",
        "       DATA DIVISION.\n",
        "       PROCEDURE DIVISION.\n",
        "           STOP RUN.\n",
    );
    let tree = parser
        .parse(source, None)
        .expect("COBOL parser returns a tree for valid comment entry");
    let root = tree.root_node();
    assert!(
        !root.has_error(),
        "unexpected parse error: {}",
        root.to_sexp()
    );
    let sexp = root.to_sexp();
    assert!(
        sexp.contains("author_section"),
        "missing author_section: {sexp}"
    );
    assert!(
        sexp.contains("comment_entry"),
        "missing comment_entry: {sexp}"
    );
    assert!(
        sexp.contains("environment_division"),
        "missing environment_division: {sexp}"
    );
    assert!(
        sexp.contains("procedure_division"),
        "missing procedure_division: {sexp}"
    );
}

#[test]
fn cobol_non_cobol_and_near_miss_keywords_do_not_overread() {
    let mut parser = cobol_parser();
    let inputs = [
        concat!(
            "# Sample Markdown Heading\n\n",
            "`bundle/` contains a fixture with a long line that exercises COMMENT_ENTRY.\n",
            "python3 tests/fixtures/sample.py /path/to/input /tmp/output\n",
        ),
        concat!(
            "       IDENTIFICATION DIVISION.\n",
            "       PROGRAM-ID. DEMO.\n",
            "       AUTHOR.\n",
            "           IDENTIFICATIOX THIS LINE EXCEEDS SHORT KEYWORD LENGTHS.\n",
            "           ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ\n",
            "       ENVIRONMENT DIVISION.\n",
        ),
    ];
    for source in inputs {
        let tree = parser
            .parse(source, None)
            .expect("COBOL parser returns a tree");
        assert_eq!(tree.root_node().kind(), "start");
    }
}

#[test]
fn cobol_short_final_line_eof_terminates() {
    let mut parser = cobol_parser();
    for source in ["a", "abcde"] {
        let tree = parser
            .parse(source, None)
            .expect("COBOL parser terminates at EOF");
        assert_eq!(tree.root_node().kind(), "start");
    }
}
