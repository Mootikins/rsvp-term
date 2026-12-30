use insta::assert_debug_snapshot;
use rsvp_term::parser::{DocumentParser, MarkdownParser};
use rsvp_term::types::TokenStyle;

#[test]
fn test_parse_simple_paragraph() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("Hello world").unwrap();

    assert_eq!(result.tokens.len(), 2);
    assert_eq!(result.tokens[0].word, "Hello");
    assert_eq!(result.tokens[1].word, "world");
}

#[test]
fn test_parse_heading() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("# Title\n\nParagraph").unwrap();

    assert_eq!(result.sections.len(), 1);
    assert_eq!(result.sections[0].title, "Title");
    assert_eq!(result.sections[0].level, 1);
}

#[test]
fn test_parse_bold() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("This is **bold** text").unwrap();

    let bold_token = result.tokens.iter().find(|t| t.word == "bold").unwrap();
    assert_eq!(bold_token.style, TokenStyle::Bold);
}

#[test]
fn test_parse_italic() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("This is *italic* text").unwrap();

    let italic_token = result.tokens.iter().find(|t| t.word == "italic").unwrap();
    assert_eq!(italic_token.style, TokenStyle::Italic);
}

#[test]
fn test_skip_code_block() {
    let parser = MarkdownParser::new();
    let result = parser
        .parse_str("Before\n\n```\ncode here\n```\n\nAfter")
        .unwrap();

    let words: Vec<&str> = result.tokens.iter().map(|t| t.word.as_str()).collect();
    assert!(!words.contains(&"code"));
    assert!(words.contains(&"Before"));
    assert!(words.contains(&"After"));
}

#[test]
fn test_skip_image() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("Before ![alt](image.png) After").unwrap();

    let words: Vec<&str> = result.tokens.iter().map(|t| t.word.as_str()).collect();
    assert!(!words.contains(&"alt"));
    assert!(!words.contains(&"image.png"));
}

// Snapshot tests for capturing full token/section structure

#[test]
fn test_snapshot_simple_doc() {
    let parser = MarkdownParser::new();
    let result = parser
        .parse_str(
            "# Hello\n\nThis is **bold** and *italic* text.\n\n## World\n\nAnother paragraph.",
        )
        .unwrap();

    assert_debug_snapshot!(result.tokens);
    assert_debug_snapshot!(result.sections);
}

#[test]
fn test_snapshot_list() {
    let parser = MarkdownParser::new();
    let result = parser
        .parse_str("- First item\n- Second item\n- Third item")
        .unwrap();

    assert_debug_snapshot!(result.tokens);
}

#[test]
fn test_snapshot_quote() {
    let parser = MarkdownParser::new();
    let result = parser
        .parse_str("> This is a quote\n> with multiple lines")
        .unwrap();

    assert_debug_snapshot!(result.tokens);
}

#[test]
fn test_parse_callout_with_folder_emoji() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("> [!folder] File: example.txt").unwrap();

    // Should parse as Callout with folder type
    assert!(!result.tokens.is_empty());
    if let rsvp_term::types::BlockContext::Callout(callout_type) = &result.tokens[0].block {
        assert_eq!(callout_type, "folder");
    } else {
        panic!(
            "Expected Callout block context, got {:?}",
            result.tokens[0].block
        );
    }
}

#[test]
fn test_inline_code_with_underscores_preserved() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("Use `my_variable_name` for x").unwrap();

    // Code with underscores should be preserved as a single word
    assert_eq!(result.tokens.len(), 4);
    assert_eq!(result.tokens[1].word, "my_variable_name");
    assert_eq!(result.tokens[1].style, rsvp_term::types::TokenStyle::Code);
}

#[test]
fn test_inline_code_with_hyphens_preserved() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("Use `my-function-name` for x").unwrap();

    // Code with hyphens should be preserved as a single word
    assert_eq!(result.tokens.len(), 4);
    assert_eq!(result.tokens[1].word, "my-function-name");
    assert_eq!(result.tokens[1].style, rsvp_term::types::TokenStyle::Code);
}

#[test]
fn test_inline_code_with_multiple_words_preserved() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("Use `my function name` for x").unwrap();

    // Inline code with multiple words should NOT be split
    assert_eq!(result.tokens.len(), 4);
    assert_eq!(result.tokens[1].word, "my function name");
    assert_eq!(result.tokens[1].style, rsvp_term::types::TokenStyle::Code);
}

#[test]
fn test_hyphenated_words_split_when_long() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("This is well-known text").unwrap();
    // "well-known" should be split into "well-" and "known" (both > 3 chars)
    assert_eq!(result.tokens.len(), 5);
    assert_eq!(result.tokens[2].word, "well-");
    assert_eq!(result.tokens[3].word, "known");
}

#[test]
fn test_short_hyphenated_words_preserved() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("This is co-op text").unwrap();
    // "co-op" should be preserved as single word (portions ≤ 3 chars)
    assert_eq!(result.tokens.len(), 4);
    assert_eq!(result.tokens[2].word, "co-op");
}

#[test]
fn test_multiple_hyphens_split() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("Check mother-in-law").unwrap();
    // "mother-in-law" → "mother-", "in-", "law"
    assert_eq!(result.tokens.len(), 4);
    assert_eq!(result.tokens[1].word, "mother-");
    assert_eq!(result.tokens[2].word, "in-");
    assert_eq!(result.tokens[3].word, "law");
}

#[test]
fn test_table_last_column_longer_pause() {
    let parser = MarkdownParser::new();
    let result = parser
        .parse_str("| Col1 | Col2 | Col3 |\n|------|------|------|\n| Data | Data | Data |")
        .unwrap();

    // Find tokens from each column
    let col1_tokens: Vec<_> = result
        .tokens
        .iter()
        .filter(|t| t.word == "Col1" || t.word == "Data")
        .take(2)
        .collect();

    let col3_tokens: Vec<_> = result.tokens.iter().filter(|t| t.word == "Col3").collect();

    // Column 3 tokens should have longer structure modifier than column 1
    // Column 1: structure_modifier should be 150 (standard new cell)
    // Column 3: structure_modifier should be > 150 (last cell special handling)
    assert!(
        col3_tokens[0].timing_hint.structure_modifier
            > col1_tokens[0].timing_hint.structure_modifier,
        "Last column should have longer pause: col3={:?} vs col1={:?}",
        col3_tokens[0].timing_hint.structure_modifier,
        col1_tokens[0].timing_hint.structure_modifier
    );
}

#[test]
fn test_keybind_table_cell_boundaries() {
    // Test a keybind-style table with 2 columns where second column has multiple words
    let parser = MarkdownParser::new();
    let result = parser
        .parse_str("| Key | Action |\n|-----|--------|\n| `j` | Move down |")
        .unwrap();

    // Find all tokens and check is_cell_start
    let cell_starts: Vec<_> = result
        .tokens
        .iter()
        .filter(|t| t.timing_hint.is_cell_start)
        .collect();

    // Should have exactly 4 cell starts: Key, Action, j, Move
    // (first word of each cell in both rows)
    assert_eq!(
        cell_starts.len(),
        4,
        "Expected 4 cell starts, got {}: {:?}",
        cell_starts.len(),
        cell_starts.iter().map(|t| &t.word).collect::<Vec<_>>()
    );

    // "down" should NOT be a cell start (it's the second word in the "Move down" cell)
    let down_token = result.tokens.iter().find(|t| t.word == "down");
    assert!(down_token.is_some(), "Should have 'down' token");
    assert!(
        !down_token.unwrap().timing_hint.is_cell_start,
        "'down' should not be a cell start"
    );
}

#[test]
fn test_star_bullet_list_parsed_same_as_dash() {
    let parser = MarkdownParser::new();
    let result = parser.parse_str("* First\n* Second\n* Third").unwrap();

    // Words should NOT contain the * marker
    let words: Vec<&str> = result.tokens.iter().map(|t| t.word.as_str()).collect();
    assert!(
        !words.iter().any(|w| w.contains('*')),
        "Words should not contain *: {:?}",
        words
    );
    assert_eq!(words, vec!["First", "Second", "Third"]);
}

fn words(content: &str) -> Vec<String> {
    MarkdownParser::new()
        .parse_str(content)
        .unwrap()
        .tokens
        .into_iter()
        .map(|t| t.word)
        .collect()
}

#[test]
fn test_frontmatter_is_not_read() {
    let content = "---\ntitle: Repro\ntags:\n  - testing\n  - bug-repro\nstatus: draft\n---\n\n# Heading\n\nBody text";

    let doc = MarkdownParser::new().parse_str(content).unwrap();

    assert_eq!(words(content), ["Heading", "Body", "text"]);
    assert_eq!(doc.sections.len(), 1);
    assert_eq!(doc.sections[0].title, "Heading");
    assert_eq!(doc.sections[0].token_start, 0);
}

#[test]
fn test_frontmatter_with_crlf_is_not_read() {
    assert_eq!(words("---\r\ntitle: Repro\r\n---\r\n\r\nBody"), ["Body"]);
}

#[test]
fn test_frontmatter_after_bom_is_not_read() {
    assert_eq!(words("\u{feff}---\ntitle: Repro\n---\nBody"), ["Body"]);
}

#[test]
fn test_frontmatter_with_dots_as_end_is_not_read() {
    assert_eq!(words("---\ntitle: Repro\n...\nBody"), ["Body"]);
}

#[test]
fn test_frontmatter_without_body_gives_no_words() {
    assert!(words("---\ntitle: Repro\n---").is_empty());
}

#[test]
fn test_indented_dashes_do_not_end_frontmatter() {
    assert_eq!(
        words("---\nnote: |\n  one\n  ---\n  two\n---\nBody"),
        ["Body"]
    );
}

#[test]
fn test_rule_before_blank_line_is_not_frontmatter() {
    assert_eq!(
        words("---\n\nFirst part\n\n---\n\nSecond part"),
        ["First", "part", "Second", "part"]
    );
}

#[test]
fn test_block_without_end_is_not_frontmatter() {
    assert_eq!(words("---\nBody text"), ["Body", "text"]);
}

#[test]
fn test_block_after_first_line_is_not_frontmatter() {
    assert_eq!(
        words("Intro\n\n---\n\nkey: value\n\n---\n\nEnd"),
        ["Intro", "key:", "value", "End"]
    );
}
