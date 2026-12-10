use sema_v0::*;
fn read(s: &str) -> Document {
    Markdown(s.into()).compose().unwrap()
}
fn text(s: &str) -> Text {
    vec![Run::Words(s.into())]
}
fn at(names: &[&str]) -> Place {
    Place(names.iter().map(|s| text(s)).collect())
}
fn check(s: &str) -> Document {
    let d = read(s);
    assert_eq!(d.print().unwrap().compose().unwrap(), d);
    d
}
#[test]
fn empty() {
    assert_eq!(check(""), Document::default());
}
#[test]
fn paragraphs_are_statements() {
    let d = check("one\ntwo\n\nthree\n");
    assert_eq!(
        d.0,
        vec![
            Block::Statement(text("one two")),
            Block::Statement(text("three"))
        ]
    );
}
#[test]
fn all_blocks() {
    let d=check("# Main\n\nA *small* __strong__ `code` [link](https://example.org).\n\n## Child\n\n```rust\nfn main() {}\n```\n\n- first\n- second\n\n> quoted\n>\n> paragraph\n\n| left | right |\n| --- | --- |\n| one | two |\n");
    assert_eq!(d.outline(Depth(1)).children.len(), 1);
    assert_eq!(d.code(&at(&["Main"])).len(), 1);
    assert_eq!(d.references(&at(&["Main"])).len(), 1);
}
#[test]
fn all_languages() {
    for lang in [
        "ethos", "datom", "rust", "nix", "shell", "ini", "mermaid", "",
    ] {
        check(&format!("```{lang}\nbody\n```\n"));
    }
}
#[test]
fn code_fence_collision() {
    let d = Document(vec![Block::Code(Code {
        language: Language::Plain,
        text: text("```\nbody"),
    })]);
    assert!(d.print().unwrap().0.starts_with("````"));
}
#[test]
fn tree_has_no_source() {
    let d = check("para\n");
    assert_eq!(d, Document(vec![Block::Statement(text("para"))]));
}
#[test]
fn skipped_heading_levels_normalize() {
    let d = check("## A\n\n#### B\n\ntext\n");
    assert_eq!(d.print().unwrap().0, "# A\n\n## B\n\ntext\n");
}
#[test]
fn trailing_hash_is_content() {
    let d = check("# C#\n");
    assert_eq!(d.outline(Depth(1)).children[0].title, Title(text("C#")));
}
#[test]
fn nested_quote_section() {
    let d = check("# Outer\n\n> # Inner\n>\n> text\n");
    assert_eq!(
        d.search(Kind::Statements, &Pattern("text".into())),
        vec![at(&["Outer", "Inner"])]
    );
}
#[test]
fn nested_list_single_block() {
    let d = check("- - child\n  - next\n");
    assert!(matches!(d.0[0], Block::List(_)));
}
#[test]
fn multi_block_list_item_refused() {
    assert!(Markdown("- first\n  - child\n".into()).compose().is_err());
}
#[test]
fn emphasis_nested_different() {
    check("*one __two__ three* and __one *two* three__\n");
}
#[test]
fn escaped_inline() {
    let d = check(r"literal \*stars\* \[brackets\] \<html\> and \\ slash");
    assert_eq!(
        plain(match &d.0[0] {
            Block::Statement(t) => t,
            _ => panic!(),
        }),
        "literal *stars* [brackets] <html> and \\ slash"
    );
}
#[test]
fn code_span_padding() {
    check("`   ` and `` `tick` `` and ` padded `\n");
}
#[test]
fn typed_place_projection_is_explicitly_incomplete() {
    let d = Document(vec![Block::Statement(vec![Run::Reference(Reference {
        text: text("go"),
        target: Target::Place(at(&["A / B", "Ünicode"])),
    })])]);
    let error = d.print().unwrap_err();
    assert_eq!(error.kind, ErrorKind::Unsupported);
    assert!(error.detail.contains("no approved Markdown projection"));
}
#[test]
fn references_in_table_and_emphasis() {
    let d=check("# [Head](https://head)\n\n*see [site](https://site)*\n\n| link |\n| --- |\n| [cell](https://cell) |\n");
    assert_eq!(d.references(&Place::default()).len(), 3);
    let place = Place(vec![vec![Run::Reference(Reference {
        text: text("Head"),
        target: Target::Url("https://head".into()),
    })]]);
    assert_eq!(d.references(&place).len(), 3);
}
#[test]
fn outline_depth() {
    let d = read("# A\n\n## B\n\n### C\n");
    assert!(d.outline(Depth(0)).children.is_empty());
    assert!(d.outline(Depth(1)).children[0].children.is_empty());
    assert_eq!(
        d.outline(Depth(3)).children[0].children[0].children.len(),
        1
    );
}
#[test]
fn query_missing_returns_empty() {
    let d = Document::default();
    assert!(d.code(&at(&["missing"])).is_empty());
    assert!(d.references(&at(&["missing"])).is_empty());
}
#[test]
fn query_duplicate_path_collects_all_matches() {
    let d = read("# A\n\n```rust\nfirst\n```\n\n# A\n\n```rust\nsecond\n```\n");
    let result = d.code(&at(&["A"]));
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].text, text("first"));
    assert_eq!(result[1].text, text("second"));
}
#[test]
fn search_kinds_literal() {
    let d = check("# A\n\nneedle\n\n```rust\nneedle\n```\n\n[other](https://needle)\n");
    for kind in [Kind::Statements, Kind::Code, Kind::References] {
        assert_eq!(d.search(kind, &Pattern("needle".into())), vec![at(&["A"])]);
    }
    assert_eq!(
        d.search(Kind::Headings, &Pattern("A".into())),
        vec![at(&["A"])]
    );
    assert!(d.search(Kind::Statements, &Pattern(".*".into())).is_empty());
}
#[test]
fn edits_mutate_atomically() {
    let mut d = read("# A\n\nold\n");
    let old = Block::Statement(text("old"));
    let new = Block::Statement(text("new"));
    d.edit(Edit::Replace {
        place: at(&["A"]),
        old,
        new: new.clone(),
    })
    .unwrap();
    assert!(d.print().unwrap().0.contains("new"));
    d.edit(Edit::Remove {
        place: at(&["A"]),
        block: new,
    })
    .unwrap();
    assert_eq!(d, read("# A\n"));
    d.edit(Edit::Insert {
        place: at(&["A"]),
        block: Block::Statement(text("added")),
    })
    .unwrap();
    assert!(d.print().unwrap().0.contains("added"));
}
#[test]
fn edit_refusal_leaves_original() {
    let mut d = read("# A\n\nold\n");
    let before = d.clone();
    let err = d
        .edit(Edit::Insert {
            place: at(&["A"]),
            block: Block::Table(vec![]),
        })
        .unwrap_err();
    assert_eq!(err.kind, RefusalKind::Invalid);
    assert_eq!(d, before);
}
#[test]
fn repeated_old_is_ambiguous() {
    let mut d = read("same\n\nsame\n");
    assert_eq!(
        d.edit(Edit::Remove {
            place: Place::default(),
            block: Block::Statement(text("same"))
        })
        .unwrap_err()
        .kind,
        RefusalKind::Ambiguous
    );
}
#[test]
fn edit_quote_section_only() {
    let mut d = check("# A\n\n> # B\n>\n> old\n");
    d.edit(Edit::Replace {
        place: at(&["A", "B"]),
        old: Block::Statement(text("old")),
        new: Block::Statement(text("new")),
    })
    .unwrap();
    assert!(d.print().unwrap().0.contains("> new"));
}
#[test]
fn unsupported_forms() {
    for s in [
        "---\ndescription: x\n---\n",
        "1. numbered\n",
        "![image](x)\n",
        "<b>html</b>\n",
        "&amp;\n",
        "~~gone~~\n",
        "```python\nx\n```\n",
        "| x |\n| :--- |\n",
        "hard  \nbreak\n",
        "setext\n===\n",
        "    indented\n",
    ] {
        assert!(Markdown(s.into()).compose().is_err(), "{s:?}");
    }
}
#[test]
fn malformed_forms() {
    for s in [
        "```rust\nunclosed\n",
        "[link](missing\n",
        "| a | b |\n| --- | --- |\n| c |\n",
    ] {
        assert!(Markdown(s.into()).compose().is_err(), "{s:?}");
    }
}
#[test]
fn accepted_crlf_normalizes() {
    let d = check("first\r\n\r\nsecond\r\n");
    assert_eq!(d.print().unwrap().0, "first\n\nsecond\n");
}
#[test]
fn print_refuses_lossy_tree() {
    let d = Document(vec![Block::Statement(vec![
        Run::Words("a".into()),
        Run::Words("b".into()),
    ])]);
    assert!(d.print().is_err());
}
#[test]
fn empty_code() {
    check("```\n```\n");
}
#[test]
fn unicode() {
    check("# 意味\n\nVaiśeṣika is meaningful.\n");
}
#[test]
fn code_span_closes_on_exact_run_only() {
    let d = check("`a``b`\n");
    assert_eq!(d.0, vec![Block::Statement(vec![Run::Code("a``b".into())])]);
    let d = check("``a```b``\n");
    assert_eq!(d.0, vec![Block::Statement(vec![Run::Code("a```b".into())])]);
}
#[test]
fn nonpunctuation_backslash_is_literal() {
    let d = check("a\\qb and \\漢字\n");
    assert_eq!(d.0, vec![Block::Statement(text("a\\qb and \\漢字"))]);
}
#[test]
fn table_retains_empty_edge_cells() {
    let d = check("||middle||\n|---|---|---|\n||value||\n");
    let Block::Table(rows) = &d.0[0] else {
        panic!()
    };
    assert_eq!(rows[0].0, vec![vec![], text("middle"), vec![]]);
    assert_eq!(rows[1].0, vec![vec![], text("value"), vec![]]);
    check("|one|two|\n|---|---|\n|a\\\\|b|\n");
}
#[test]
fn lazy_container_continuation_is_refused() {
    for source in ["- first\nsecond\n", "> first\nsecond\n"] {
        let error = Markdown(source.into()).compose().unwrap_err();
        assert_eq!(error.kind, ErrorKind::Unsupported);
        assert_eq!(error.line, 2);
        assert!(error.detail.contains("lazy container"));
    }
    check("- first\n\nsecond\n");
    check("> first\n\nsecond\n");
    check("- first\n# New section\n");
}
#[test]
fn underscores_inside_words_are_literal() {
    let d = check("hello_world_again and a__b__c\n");
    assert_eq!(
        d.0,
        vec![Block::Statement(text("hello_world_again and a__b__c"))]
    );
    let d = check("_hello_world_\n");
    assert_eq!(
        d.0,
        vec![Block::Statement(vec![Run::Emphasis(text("hello_world"))])]
    );
}
#[test]
fn public_deep_tree_fallible_operations_refuse() {
    let mut block = Block::Statement(text("leaf"));
    for _ in 0..100 {
        block = Block::Quote(vec![block]);
    }
    let mut d = Document(vec![block]);
    assert_eq!(d.print().unwrap_err().kind, ErrorKind::Limit);
    assert!(d.code(&Place::default()).is_empty());
    assert!(d.references(&Place::default()).is_empty());
    assert_eq!(
        d.edit(Edit::Insert {
            place: Place::default(),
            block: Block::Statement(text("new"))
        })
        .unwrap_err()
        .kind,
        RefusalKind::Invalid
    );
    assert!(d.outline(Depth(100)).children.is_empty());
    assert_eq!(
        d.search(Kind::Statements, &Pattern("leaf".into())),
        vec![Place::default()]
    );
}
#[test]
fn public_deep_inline_tree_print_refuses() {
    let mut t = text("leaf");
    for _ in 0..100 {
        t = vec![Run::Emphasis(t)];
    }
    let d = Document(vec![Block::Statement(t)]);
    assert_eq!(d.print().unwrap_err().kind, ErrorKind::Limit);
    assert_eq!(
        d.search(Kind::Statements, &Pattern("leaf".into())),
        vec![Place::default()]
    );
}
#[test]
fn infallible_queries_use_iterative_deep_inline_walks() {
    let mut t = vec![Run::Reference(Reference {
        text: text("needle"),
        target: Target::Url("https://example.org".into()),
    })];
    for _ in 0..100 {
        t = vec![Run::Emphasis(t)];
    }
    let d = Document(vec![Block::Section(Section {
        title: Title(t),
        blocks: vec![],
    })]);
    assert_eq!(d.outline(Depth(1)).children.len(), 1);
    assert_eq!(
        d.search(Kind::References, &Pattern("needle".into())).len(),
        1
    );
}
#[test]
fn whitespace_adjacent_emphasis_markers_stay_literal() {
    for source in [
        "a _ b _ c",
        "a ** b ** c",
        "a * b * c",
        "_ foo_",
        "__ foo__",
    ] {
        let d = check(&format!("{source}\n"));
        assert_eq!(d.0, vec![Block::Statement(text(source))]);
    }
}
#[test]
fn emphasis_flanking_observes_punctuation_and_words() {
    for source in ["a_!b!_c", "a__!b!__c", "*unclosed"] {
        let d = check(&format!("{source}\n"));
        if !source.contains('*') {
            assert_eq!(d.0, vec![Block::Statement(text(source))]);
        }
    }
    let d = check("a*b*c and a**b**c\n");
    assert!(
        matches!(&d.0[0],Block::Statement(t) if t.iter().any(|r|matches!(r,Run::Emphasis(_))) && t.iter().any(|r|matches!(r,Run::Strong(_))))
    );
    check("(*inside*) and _hello_world_\n");
}

#[test]
fn markdown_targets_stay_exact_urls() {
    for target in [
        "#heading",
        "#sema:A/B",
        "../relative",
        "https://example.org/a#b",
    ] {
        let d = check(&format!("[go]({target})\n"));
        assert_eq!(
            d.0,
            vec![Block::Statement(vec![Run::Reference(Reference {
                text: text("go"),
                target: Target::Url(target.into())
            })])]
        );
    }
}

#[test]
fn negative_outline_depth_is_total() {
    assert!(read("# A\n").outline(Depth(-1)).children.is_empty());
}
#[test]
fn rich_code_text_has_explicit_projection_gap() {
    let d = Document(vec![Block::Code(Code {
        language: Language::Plain,
        text: vec![Run::Emphasis(text("code"))],
    })]);
    assert_eq!(d.print().unwrap_err().kind, ErrorKind::Unsupported);
}

#[test]
fn empty_fence_body_has_empty_text() {
    let d = check("```\n\n```\n");
    assert_eq!(
        d.0,
        vec![Block::Code(Code {
            language: Language::Plain,
            text: vec![]
        })]
    );
}
#[test]
fn total_reference_query_collects_duplicate_sections_once_each() {
    let d = read("# A\n\n[one](#one)\n\n## B\n\n[two](#two)\n\n# A\n\n[three](#three)\n");
    assert_eq!(
        d.references(&at(&["A"]))
            .iter()
            .map(|r| plain(&r.text))
            .collect::<Vec<_>>(),
        vec!["one", "two", "three"]
    );
    assert_eq!(d.references(&Place::default()).len(), 3);
}

#[test]
fn nested_same_marker_emphasis_is_refused_before_reinterpretation() {
    for source in ["*a *b* c*\n", "_a _b_ c_\n", "**a **b** c**\n"] {
        let error = Markdown(source.into()).compose().unwrap_err();
        assert_eq!(error.kind, ErrorKind::Unsupported);
        assert!(error.detail.contains("same-marker"));
    }
}
#[test]
fn literal_inner_markers_remain_content() {
    for source in ["*a * b*\n", "_a _ b_\n", "**a ** b**\n", "*a \\*b\\* c*\n"] {
        check(source);
    }
}
