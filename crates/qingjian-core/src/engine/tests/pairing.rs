//! 成对符号（#928）：中文引号的左右交替与补右半边、跳过配合得上；英文缺省不成对；离开光标后不再认补过的右半边。

use super::*;
use crate::PairEdit;

#[test]
fn chinese_quotes_pair_and_the_closing_quote_skips() {
    let mut engine = engine();
    let open = engine.punctuate('"').unwrap();
    assert_eq!(
        engine.pair_punctuation(open, false),
        Some(PairEdit::Insert {
            text: "“”".to_owned(),
            back: 1
        })
    );
    // 中间打了字，再敲 " 转出右引号，正是补上的那个
    engine.note_passthrough('a');
    let close = engine.punctuate('"').unwrap();
    assert_eq!(close, "”");
    assert_eq!(
        engine.pair_punctuation(close, false),
        Some(PairEdit::Skip { closer: '”' })
    );
}

#[test]
fn a_stale_quote_toggle_still_opens_a_pair() {
    // 交替状态停在「下一个是右引号」（上次只敲了左引号）：开着成对时仍补一对左右引号
    let mut engine = engine();
    engine.set_pair_punctuation(false, false);
    assert_eq!(engine.punctuate('"'), Some("“"));
    engine.set_pair_punctuation(true, false);
    let quote = engine.punctuate('"').unwrap();
    assert_eq!(quote, "”");
    assert_eq!(
        engine.pair_punctuation(quote, false),
        Some(PairEdit::Insert {
            text: "“”".to_owned(),
            back: 1
        })
    );
    // 接着敲 " 转出右引号，跳过补上的那个；再敲又是左引号
    let close = engine.punctuate('"').unwrap();
    assert_eq!(
        engine.pair_punctuation(close, false),
        Some(PairEdit::Skip { closer: '”' })
    );
    assert_eq!(engine.punctuate('"'), Some("“"));
}

#[test]
fn english_pairs_only_when_switched_on() {
    let mut engine = engine();
    assert_eq!(engine.pair_punctuation("(", true), None);
    // 总开关关着时，单独打开英文模式也不补全
    engine.set_pair_punctuation(false, true);
    assert_eq!(engine.pair_punctuation("(", true), None);
    engine.set_pair_punctuation(true, true);
    assert_eq!(
        engine.pair_punctuation("(", true),
        Some(PairEdit::Insert {
            text: "()".to_owned(),
            back: 1
        })
    );
    assert_eq!(engine.pair_backspace(), Some(('(', ')')));
}

#[test]
fn leaving_the_caret_forgets_inserted_closers() {
    let mut engine = engine();
    let open = engine.punctuate('(').unwrap();
    assert!(engine.pair_punctuation(open, false).is_some());
    engine.break_chain();
    assert_eq!(engine.pair_punctuation("）", false), None);
    assert_eq!(engine.pair_backspace(), None);
}

#[test]
fn selection_pair_wraps_chinese_on_the_left_half_and_ascii_on_the_right_half() {
    let mut engine = engine();
    assert_eq!(engine.selection_pair("（", false), Some(('（', '）')));
    assert_eq!(engine.selection_pair("“", false), Some(('“', '”')));
    // 补过一个右引号之后，`”` 才按右半边给 ASCII 引号；否则普通成对会把它当左引号补一对。
    let open = engine.punctuate('"').unwrap();
    assert!(engine.pair_punctuation(open, false).is_some());
    assert_eq!(engine.selection_pair("”", false), Some(('"', '"')));
    assert_eq!(engine.selection_pair("）", false), Some(('(', ')')));
    assert_eq!(engine.selection_pair("]", false), Some(('[', ']')));
    assert_eq!(engine.selection_pair("<", false), Some(('<', '>')));
    assert_eq!(engine.selection_pair("'", false), Some(('\'', '\'')));
    assert_eq!(engine.selection_pair("，", false), None);
}

#[test]
fn selection_pair_is_chinese_pairing_only_and_skips_ides() {
    let mut engine = engine();
    engine.set_pair_punctuation(false, false);
    assert_eq!(engine.selection_pair("（", false), None);
    engine.set_pair_punctuation(true, false);
    // 英文模式不做选区包裹
    assert_eq!(engine.selection_pair("(", true), None);
    engine.set_application(Some("Code.exe".to_owned()));
    assert_eq!(engine.selection_pair("（", false), None);
    assert_eq!(engine.selection_pair("）", false), None);
    engine.set_application(Some("notepad.exe".to_owned()));
    assert_eq!(engine.selection_pair("（", false), Some(('（', '）')));
}

#[test]
fn selection_pair_quotes_follow_the_open_pair_like_normal_typing() {
    let mut engine = engine();
    // 成对记录里确实补过一个右引号：这一下是右半边 → ASCII 引号对
    let open = engine.punctuate('"').unwrap();
    assert!(engine.pair_punctuation(open, false).is_some());
    assert_eq!(
        engine.selection_pair("”", false),
        Some(('"', '"')),
        "pending closer ⇒ right-half key ⇒ ASCII pair"
    );
    // 清掉成对记录（换应用 / 包裹完成）后交替状态可能停在上一次；普通成对会把它当左引号补一对，
    // 选区包裹也要按左半边给中文对。
    engine.note_selection_wrapped();
    assert_eq!(engine.selection_pair("”", false), Some(('“', '”')));
}

#[test]
fn selection_wrapped_starts_quotes_over_without_a_pending_closer() {
    let mut engine = engine();
    let open = engine.punctuate('"').unwrap();
    assert!(matches!(
        engine.pair_punctuation(open, false),
        Some(PairEdit::Insert { .. })
    ));
    engine.note_selection_wrapped();
    assert_eq!(engine.pair_backspace(), None);
    assert_eq!(engine.punctuate('"'), Some("“"));
    assert_eq!(
        engine.pair_punctuation("“", false),
        Some(PairEdit::Insert {
            text: "“”".to_owned(),
            back: 1
        })
    );
}
