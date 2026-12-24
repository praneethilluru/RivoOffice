// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Paragraph traversal inside whole selected blocks, including nested tables.
use rivo_doc_model::Block;
// limit-ok: tables nest at most rivo_doc_model::MAX_TABLE_NESTING (64) levels in a document that is read or made, so this walk of cells inside cells is at most that deep
pub(super) fn each_paragraph(blocks:&mut [Block],update:&mut impl FnMut(&mut rivo_doc_model::FlowParagraph)) {
    for block in blocks {match block {
        Block::Paragraph(p)=>update(p),
        Block::Table(t)=>for row in &mut t.rows {for cell in &mut row.cells {each_paragraph(&mut cell.blocks,update);}},
    }}
}
// limit-ok: tables nest at most rivo_doc_model::MAX_TABLE_NESTING (64) levels in a document that is read or made, so this walk of cells inside cells is at most that deep
pub(super) fn paragraphs(blocks:&[Block])->Vec<&rivo_doc_model::FlowParagraph> {
    let mut result=Vec::new();
    for block in blocks {match block {
        Block::Paragraph(p)=>result.push(p),
        Block::Table(t)=>for row in &t.rows {for cell in &row.cells {result.extend(paragraphs(&cell.blocks));}},
    }}
    result
}

#[cfg(test)]
mod limits_tests {
    use super::*;
    use rivo_doc_model::{Block, FlowCell, FlowRow, FlowTable};

    /// Tables nested to `MAX_TABLE_NESTING` (the deepest a document is read or made with) are walked in a thread with the default 2 MiB stack, and the wildcard pattern longer than Word's
    /// Find what box takes is refused (GitHub issues #350, #351).
    #[test]
    fn tables_nested_to_the_limit_are_walked_and_a_long_pattern_is_refused() {
        std::thread::Builder::new()
            .stack_size(2 << 20)
            .spawn(|| {
                let mut blocks = vec![Block::Paragraph(Default::default())];
                for _ in 0..rivo_doc_model::MAX_TABLE_NESTING {
                    let cell = FlowCell { blocks, ..Default::default() };
                    blocks = vec![Block::Table(FlowTable { rows: vec![FlowRow { cells: vec![cell], ..Default::default() }], ..Default::default() })];
                }
                assert_eq!(paragraphs(&blocks).len(), 1);
                let mut n = 0;
                each_paragraph(&mut blocks, &mut |_| n += 1);
                assert_eq!(n, 1);
                assert!(crate::wildcard::parse_wildcard(&"(".repeat(100_000)).is_err());
                assert!(crate::wildcard::parse_wildcard(&"a".repeat(crate::wildcard::MAX_PATTERN_CHARS)).is_ok());
            })
            .unwrap()
            .join()
            .expect("no overflow");
    }
}
