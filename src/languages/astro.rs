use std::{collections::BTreeSet, ops};

use miette::LabeledSpan;
use tree_sitter::{Language, Node, Parser, Point, Range, Tree};

use crate::{configuration::Rules, error::Failure, spacing, syntax};

use super::javascript;

const FENCE: &str = "---";

pub(crate) fn breathe(source: &str, rules: &Rules) -> Result<String, Failure> {
    let mut insertions = BTreeSet::new();
    let mut typescript = parser(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())?;

    let mut collect = |region| {
        let tree = parse(&mut typescript, source, region)?;

        syntax::collect(
            source,
            &tree,
            rules,
            &javascript::POLICY,
            &[],
            &mut insertions,
        )
    };

    let markup = match opening(source) {
        Some(start) => frontmatter(source, start, &mut collect)?,
        None => 0,
    };

    let tree = parse(
        &mut parser(&tree_sitter_astro_next::LANGUAGE.into())?,
        source,
        markup..source.len(),
    )?;

    scripts(tree.root_node(), source, &mut collect)?;

    Ok(spacing::apply(source, insertions))
}

fn parser(language: &Language) -> Result<Parser, Failure> {
    let mut parser = Parser::new();

    parser
        .set_language(language)
        .map_err(|error| error.to_string())?;

    Ok(parser)
}

fn parse(parser: &mut Parser, source: &str, region: ops::Range<usize>) -> Result<Tree, Failure> {
    parser
        .set_included_ranges(&[Range {
            start_byte: region.start,
            end_byte: region.end,
            start_point: point(source, region.start),
            end_point: point(source, region.end),
        }])
        .map_err(|error| error.to_string())?;

    Ok(parser.parse(source, None).ok_or("Could not parse source")?)
}

fn point(source: &str, offset: usize) -> Point {
    let preceding = &source[..offset];

    Point {
        row: preceding.bytes().filter(|byte| *byte == b'\n').count(),
        column: offset - preceding.rfind('\n').map_or(0, |newline| newline + 1),
    }
}

fn opening(source: &str) -> Option<usize> {
    let mut remaining = source.trim_start();

    while let Some(comment) = remaining.strip_prefix("<!--") {
        remaining = comment.split_once("-->")?.1.trim_start();
    }

    remaining
        .strip_prefix(FENCE)
        .map(|remaining| source.len() - remaining.len())
}

fn frontmatter(
    source: &str,
    start: usize,
    collect: &mut impl FnMut(ops::Range<usize>) -> Result<(), Failure>,
) -> Result<usize, Failure> {
    let mut failure = None;
    let mut position = start;

    for line in source[start..].split_inclusive('\n') {
        if position > start
            && let Some(remaining) = line.trim_start().strip_prefix(FENCE)
        {
            match collect(start..position) {
                Ok(()) => return Ok(position + line.len() - remaining.len()),

                Err(error) => {
                    failure.get_or_insert(error);
                }
            }
        }

        position += line.len();
    }

    Err(failure.unwrap_or_else(|| {
        Failure::syntax(
            source,
            vec![LabeledSpan::new_with_span(
                Some("Unclosed frontmatter".to_owned()),
                start - FENCE.len()..start,
            )],
        )
    }))
}

fn scripts(
    node: Node<'_>,
    source: &str,
    collect: &mut impl FnMut(ops::Range<usize>) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let script = node.kind() == "script_element";

    if script && !executable(node, source) {
        return Ok(());
    }

    let mut cursor = node.walk();

    for child in node.named_children(&mut cursor) {
        if script && child.kind() == "raw_text" {
            collect(child.byte_range())?;
        } else {
            scripts(child, source, collect)?;
        }
    }

    Ok(())
}

fn executable(script: Node<'_>, source: &str) -> bool {
    let Some(tag) = script.named_child(0) else {
        return false;
    };

    let mut cursor = tag.walk();

    tag.named_children(&mut cursor)
        .filter(|child| child.kind() == "attribute")
        .filter_map(|attribute| source[attribute.byte_range()].split_once('='))
        .find(|(name, _)| name.trim_end() == "type")
        .is_none_or(|(_, value)| {
            matches!(
                value.trim_start().trim_matches(['"', '\'']),
                "" | "module" | "text/javascript" | "application/javascript"
            )
        })
}
