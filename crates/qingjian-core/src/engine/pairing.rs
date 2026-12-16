//! 成对符号（#928）的引擎入口：壳在一个符号要上屏前问 [`Engine::pair_punctuation`]，没在组句时按退格问 [`Engine::pair_backspace`]。
//! 规则在 [`crate::punctuation::Pairs`]。

use super::Engine;
use crate::punctuation::{self, PairEdit};

impl Engine {
    /// 成对符号开关：`chinese` 是总开关（管中文与日文模式），`english` 管英文模式且只在总开关打开时生效。
    pub fn set_pair_punctuation(&mut self, chinese: bool, english: bool) {
        self.pair_punctuation = (chinese, chinese && english);
    }

    /// 符号 `text` 要上屏了（中文模式是转好的全角标点，英文模式是原字符）；`english` 是当前在英文模式。
    /// 返回 `None` 照常上屏，否则按 [`PairEdit`] 改文档。补上的右半边不管开关，敲到时都跳过。
    pub fn pair_punctuation(&mut self, text: &str, english: bool) -> Option<PairEdit> {
        let enabled = if english {
            self.pair_punctuation.1
        } else {
            self.pair_punctuation.0
        };
        self.punctuation.pair(text, enabled)
    }

    /// 有选区时按一个括号键，要包住选区的左右两半。只在中文模式、成对开关开着、
    /// 且宿主不是 IDE 时生效；`text` 是已经按当前模式转好的标点（全角或半角）。
    /// 规则纯查表、不动成对状态；壳做完包裹后用 [`Self::note_selection_wrapped`] 把状态归零。
    pub fn selection_pair(&self, text: &str, english: bool) -> Option<(char, char)> {
        if english
            || !self.pair_punctuation.0
            || punctuation::is_ide_application(self.application())
        {
            return None;
        }
        // 引号的「左半边 / 右半边」跟普通成对走同一套判定：成对记录里没有等着跳过的右引号时，
        // 哪怕交替状态停在上一次，这一下也按左引号（中文对）包选区；只有确实有补过的右引号才按右半边出 ASCII 对。
        let text = match text {
            "”" if !self.punctuation.closes('”') => "“",
            "’" if !self.punctuation.closes('’') => "‘",
            _ => text,
        };
        punctuation::selection_pair(text)
    }

    /// 壳已经在选区内完成包裹：清掉这次按键记下的普通成对状态，下一对括号重新开始。
    pub fn note_selection_wrapped(&mut self) {
        self.punctuation.note_selection_wrapped();
    }

    /// 没在组句时按了退格：刚补完一对、中间什么都没打时返回这一对，壳核对光标前后正是它们就一起删，
    /// 对不上就照常退格。
    pub fn pair_backspace(&mut self) -> Option<(char, char)> {
        self.punctuation.pairs().backspace()
    }
}
