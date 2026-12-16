//! 中文模式下的全角标点，以及各模式通用的成对符号（[`Pairs`]）。
//!
//! 组句期间 `,` `.` 是翻页键、`-` `=` 也是，这些由壳决定；这里只回答「这个半角字符在中文模式下该变成什么」。

mod pairs;

pub use pairs::{PairEdit, Pairs, selection_pair};

/// 宿主是不是代码编辑器 / IDE。选中文字后不替它们包括号：编辑器自己会处理选区，输入法别抢。
/// Windows 看 exe 名（小写），macOS 看 bundle identifier（小写）；认不出来一律当普通应用。
pub fn is_ide_application(app: Option<&str>) -> bool {
    let Some(app) = app.map(str::trim).filter(|app| !app.is_empty()) else {
        return false;
    };
    let lower = app.to_ascii_lowercase();
    let exe = lower.rsplit(['\\', '/']).next().unwrap_or(&lower);
    const IDE_EXES: &[&str] = &[
        "code.exe",
        "code - insiders.exe",
        "code-insiders.exe",
        "codium.exe",
        "cursor.exe",
        "windsurf.exe",
        "trae.exe",
        "trae cn.exe",
        "devenv.exe",
        "studio64.exe",
        "studio.exe",
        "eclipse.exe",
        "sublime_text.exe",
        "zed.exe",
        "notepad++.exe",
        "atom.exe",
        "brackets.exe",
        "qtcreator.exe",
        "codeblocks.exe",
        "devcpp.exe",
        "fleet.exe",
        "gvim.exe",
        "neovide.exe",
        "nvim-qt.exe",
        "emacs.exe",
        "runemacs.exe",
        "helix.exe",
        "hx.exe",
        "dreamweaver.exe",
    ];
    if IDE_EXES.contains(&exe) {
        return true;
    }
    // JetBrains 的 exe 有的带 64：idea64.exe、pycharm64.exe……
    if let Some(stem) = exe.strip_suffix(".exe") {
        let stem = stem.strip_suffix("64").unwrap_or(stem);
        const JETBRAINS_STEMS: &[&str] = &[
            "idea",
            "pycharm",
            "webstorm",
            "goland",
            "clion",
            "rider",
            "phpstorm",
            "rubymine",
            "datagrip",
            "dataspell",
            "aqua",
            "rustrover",
        ];
        if JETBRAINS_STEMS.contains(&stem) {
            return true;
        }
    }
    // macOS 的 bundle identifier。JetBrains 系统一是 com.jetbrains.*；Sublime 是 com.sublimetext.*。
    const IDE_BUNDLES: &[&str] = &[
        "com.microsoft.vscode",
        "com.microsoft.vscodeinsiders",
        "com.vscodium.codium",
        "com.vscodium.vscodium",
        "com.cursor.cursor",
        "com.exafunction.windsurf",
        "com.trae.app",
        "com.apple.dt.xcode",
        "com.google.android.studio",
        "dev.zed.zed",
        "com.github.atom",
        "org.eclipse.eclipse",
        "com.neovide.neovide",
        "org.vim.macvim",
        "com.qvacua.vimr",
        "com.barebones.bbedit",
        "com.macromates.textmate",
        "com.coteditor.coteditor",
        "com.panic.nova",
    ];
    if IDE_BUNDLES.contains(&lower.as_str()) {
        return true;
    }
    const IDE_BUNDLE_PREFIXES: &[&str] = &["com.jetbrains.", "com.sublimetext."];
    IDE_BUNDLE_PREFIXES
        .iter()
        .any(|prefix| lower.starts_with(prefix))
}

/// 这个半角字符是不是会转成全角标点的一员（`,` `.` `?` `!` 引号、括号这些）。
/// 壳用它分流组句中的标点：会转的先把高亮候选上屏再补标点（`nihao,` 一气打完「你好，」），
/// 其余（`-` `/` `@`）仍进英文直输段。数字后的 `.` 保持半角是 [`Punctuation::convert`] 的状态决定的，
/// 这里照算「会转」，上屏候选后交给它判断即可。
pub fn converts(c: char) -> bool {
    matches!(
        c,
        ',' | '.'
            | '?'
            | '!'
            | ':'
            | ';'
            | '('
            | ')'
            | '['
            | ']'
            | '{'
            | '}'
            | '<'
            | '>'
            | '\\'
            | '^'
            | '_'
            | '$'
            | '~'
            | '"'
            | '\''
            | '`'
    )
}

/// 引号成对切换与成对符号的状态。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Punctuation {
    /// 下一个 `"` 是左引号。
    double_quote_open: bool,

    /// 下一个 `'` 是左引号。
    single_quote_open: bool,

    /// 上一个上屏字符是 ASCII 数字：`3.14` 里的 `.` 保持半角。
    after_digit: bool,

    /// 补过、还没跳过的右半边。
    pairs: Pairs,
}

impl Punctuation {
    /// 半角字符对应的全角标点；不需要转换的返回 `None`，壳把原字符交给应用。
    pub fn convert(&mut self, c: char) -> Option<&'static str> {
        let after_digit = std::mem::replace(&mut self.after_digit, false);
        let converted = match c {
            ',' => "，",
            '.' if after_digit => return None,
            '.' => "。",
            '?' => "？",
            '!' => "！",
            ':' => "：",
            ';' => "；",
            '(' => "（",
            ')' => "）",
            '[' => "【",
            ']' => "】",
            // macOS / Windows 键盘 ⇧[ ⇧] 产生的字符；与 [ ] 的方头括号区分，出直角引号
            '{' => "「",
            '}' => "」",
            '<' => "《",
            '>' => "》",
            '\\' => "、",
            '^' => "……",
            '_' => "——",
            '$' => "￥",
            '~' => "～",
            // 外国人名的间隔号（约翰·史密斯），与微软拼音、搜狗一致（issue #831）
            '`' => "·",
            '"' => {
                self.double_quote_open = !self.double_quote_open;
                if self.double_quote_open { "“" } else { "”" }
            }
            '\'' => {
                self.single_quote_open = !self.single_quote_open;
                if self.single_quote_open { "‘" } else { "’" }
            }
            _ => return None,
        };
        Some(converted)
    }

    /// 壳把没有转换的字符原样交给应用后调用，用来记住「刚打了数字」。
    pub fn note_passthrough(&mut self, c: char) {
        self.after_digit = c.is_ascii_digit();
        self.pairs.note_typed();
    }

    /// 有文本上屏后调用（候选、拼音、英文词），数字状态按最后一个字符更新。
    pub fn note_committed(&mut self, text: &str) {
        self.after_digit = text.chars().last().is_some_and(|c| c.is_ascii_digit());
        self.pairs.note_typed();
    }

    /// 成对符号的记录，见 [`Pairs`]。
    pub fn pairs(&mut self) -> &mut Pairs {
        &mut self.pairs
    }

    /// 成对记录里是不是正等着跳过这个右半边（只读，不改状态）。
    pub fn closes(&self, closer: char) -> bool {
        self.pairs.closes(closer)
    }

    /// 有选区的括号包裹已经完成（壳做了文档编辑）：清掉刚记下的普通成对状态；
    /// 下一次按引号应当重新从左引号开始，不能接着上一次的左右交替。
    pub fn note_selection_wrapped(&mut self) {
        self.pairs.clear();
        self.double_quote_open = false;
        self.single_quote_open = false;
        self.after_digit = false;
    }

    /// 符号 `text` 要上屏了，按成对规则改（见 [`Pairs::edit`]）。开着成对时中文弯引号的左右由成对记录定：
    /// 补过、还没跳过的右引号才是右引号，别的一律当左引号补一对——交替状态可能停在上一次（删掉过半边、挪过光标），
    /// 不能再信它；左右交替跟着成对记录走，关了成对之后接着交替也是对的。
    pub fn pair(&mut self, text: &str, enabled: bool) -> Option<PairEdit> {
        let text = match text {
            "”" if enabled && !self.pairs.closes('”') => "“",
            "’" if enabled && !self.pairs.closes('’') => "‘",
            _ => text,
        };
        let edit = self.pairs.edit(text, enabled);
        match &edit {
            Some(PairEdit::Insert { text, .. }) if text.starts_with('“') => {
                self.double_quote_open = true
            }
            Some(PairEdit::Insert { text, .. }) if text.starts_with('‘') => {
                self.single_quote_open = true
            }
            Some(PairEdit::Skip { closer: '”' }) => self.double_quote_open = false,
            Some(PairEdit::Skip { closer: '’' }) => self.single_quote_open = false,
            _ => {}
        }
        edit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_common_marks_and_toggles_quotes() {
        let mut p = Punctuation::default();
        assert_eq!(p.convert(','), Some("，"));
        assert_eq!(p.convert('"'), Some("“"));
        assert_eq!(p.convert('"'), Some("”"));
        assert_eq!(p.convert('\''), Some("‘"));
        assert_eq!(p.convert('\''), Some("’"));
        assert_eq!(p.convert('a'), None);
        assert_eq!(p.convert('-'), None);
    }

    // macOS 壳把 ⇧[ / ⇧] 当作字符 { / } 传进来，没有映射就原样上屏了半角花括号（issue #228）
    #[test]
    fn shifted_brackets_map_to_corner_quotes() {
        let mut p = Punctuation::default();
        assert_eq!(p.convert('{'), Some("「"));
        assert_eq!(p.convert('}'), Some("」"));
        assert_eq!(p.convert('['), Some("【"));
        assert_eq!(p.convert(']'), Some("】"));
    }

    #[test]
    fn backtick_maps_to_middle_dot() {
        assert_eq!(Punctuation::default().convert('`'), Some("·"));
    }

    #[test]
    fn period_after_digit_stays_ascii() {
        let mut p = Punctuation::default();
        p.note_passthrough('3');
        assert_eq!(p.convert('.'), None);
        assert_eq!(p.convert('.'), Some("。"));
        p.note_committed("第1");
        assert_eq!(p.convert('.'), None);
        p.note_committed("开发");
        assert_eq!(p.convert('.'), Some("。"));
    }

    /// `converts` 与 `convert` 能转的字符集合一致（`after_digit` 的 `.` 除外，那是状态决定的）。
    #[test]
    fn converts_covers_exactly_the_convertible_characters() {
        for c in ('\t'..='~').filter(char::is_ascii_graphic) {
            let convertible = Punctuation::default().convert(c).is_some();
            assert_eq!(converts(c), convertible, "{c}");
        }
        assert!(converts('\''));
        assert!(!converts('a'));
        assert!(!converts('-'));
        assert!(!converts('/'));
        assert!(!converts('@'));
        assert!(!converts('中'));
    }

    #[test]
    fn selection_wrapped_resets_quote_state_for_the_next_quote() {
        let mut p = Punctuation::default();
        assert_eq!(p.convert('"'), Some("“"));
        p.note_selection_wrapped();
        assert_eq!(p.convert('"'), Some("“"));
        assert_eq!(p.convert('"'), Some("”"));
        assert_eq!(p.convert('"'), Some("“"));
    }

    #[test]
    fn ide_hosts_are_recognized_by_exe_or_bundle() {
        for app in [
            "Code.exe",
            r"C:\Program Files\Microsoft VS Code\Code.exe",
            "devenv.exe",
            "idea64.exe",
            "pycharm64.exe",
            "studio64.exe",
            "sublime_text.exe",
            "cursor.exe",
        ] {
            assert!(is_ide_application(Some(app)), "{app}");
        }
        for bundle in [
            "com.microsoft.VSCode",
            "com.jetbrains.intellij",
            "com.sublimetext.4",
            "com.apple.dt.Xcode",
            "com.google.android.studio",
        ] {
            assert!(is_ide_application(Some(bundle)), "{bundle}");
        }
        for app in [
            "notepad.exe",
            "winword.exe",
            "chrome.exe",
            "msedge.exe",
            "com.apple.TextEdit",
            "com.apple.Safari",
            "",
        ] {
            assert!(!is_ide_application(Some(app)), "{app}");
        }
        assert!(!is_ide_application(None));
    }
}
