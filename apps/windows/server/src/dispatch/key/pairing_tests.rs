//! 成对符号（#928）：中文括号补右半边、光标退回；紧接着的右半边让 DLL 核对后跳过；
//! 英文模式缺省不成对，开了才补半角括号。有选区时带 `WrapOr*` 编辑（选中文字包起来），
//! IDE 与旧 DLL 仍走普通成对路径。
use crate::dispatch::{Router, RouterConfig};
use qingjian_core::Engine;
use qingjian_dictionary::Dictionary;
use qingjian_platform::Config;
use qingjian_platform::protocol::{
    CaretEdit, ClientMessage, KeyEvent, KeyModifiers, KeyOutcome, PROTOCOL_VERSION, ServerMessage,
    SessionId,
};

/// 回 (吃不吃, 上屏文本, 光标编辑)。
fn press(router: &mut Router, event: KeyEvent) -> (KeyOutcome, Option<String>, Option<CaretEdit>) {
    match router.handle(ClientMessage::Key {
        session: SessionId(1),
        event,
    }) {
        Some(ServerMessage::KeyResult {
            outcome,
            commit,
            caret,
            ..
        }) => (outcome, commit, caret),
        other => panic!("expected key result, got {other:?}"),
    }
}

fn typed(c: char, modifiers: KeyModifiers) -> KeyEvent {
    // 虚拟键码对标点无所谓，按字符走；避开小键盘段
    KeyEvent::new(0xBA, Some(c), modifiers)
}

fn router() -> Router {
    router_with_app(None, PROTOCOL_VERSION)
}

fn router_with_app(app: Option<&str>, protocol: u32) -> Router {
    let mut router = Router::new(
        Engine::new(Dictionary::parse("你\tni\t9000\n").unwrap()),
        RouterConfig::default(),
    );
    router.handle(ClientMessage::OpenSession {
        session: SessionId(1),
        app: app.map(str::to_owned),
        protocol,
    });
    // 按 Windows 的缺省（中文开、英文关）显式设：配置缺省随平台不同，这些测试在 macOS 上也跑
    router.engine.set_pair_punctuation(true, false);
    router
}

fn wrap_back(open: char, close: char) -> Option<CaretEdit> {
    Some(CaretEdit::WrapOrBack {
        open,
        close,
        back: 1,
    })
}

#[test]
fn chinese_brackets_pair_and_the_closer_skips() {
    let mut router = router();
    let chinese = KeyModifiers::default();
    assert_eq!(
        press(&mut router, typed('(', chinese)),
        (
            KeyOutcome::Consumed,
            Some("（）".to_owned()),
            wrap_back('（', '）')
        )
    );
    // 中间打了字之后敲右括号：交给 DLL 核对后跳过
    press(&mut router, typed('1', chinese));
    assert_eq!(
        press(&mut router, typed(')', chinese)),
        (
            KeyOutcome::Consumed,
            Some("）".to_owned()),
            Some(CaretEdit::WrapOrSkip {
                open: '(',
                close: ')',
                closer: '）'
            })
        )
    );
}

#[test]
fn english_mode_pairs_half_width_only_when_switched_on() {
    let mut router = router();
    let english = KeyModifiers {
        english_mode: true,
        ..KeyModifiers::default()
    };
    assert_eq!(
        press(&mut router, typed('(', english)),
        (KeyOutcome::Passthrough, None, None)
    );
    router.engine.set_pair_punctuation(true, true);
    assert_eq!(
        press(&mut router, typed('(', english)),
        (
            KeyOutcome::Consumed,
            Some("()".to_owned()),
            Some(CaretEdit::Back(1))
        )
    );
}

#[test]
fn startup_config_applies_both_pair_switches() {
    let mut config = Config::default();
    config.general.pair_punctuation = false;
    config.general.english_pair_punctuation = true;
    let mut router = Router::new(
        Engine::new(Dictionary::parse("你\tni\t9000\n").unwrap()),
        RouterConfig::from(&config),
    );
    router.handle(ClientMessage::OpenSession {
        session: SessionId(1),
        app: None,
        protocol: PROTOCOL_VERSION,
    });

    assert_eq!(
        press(&mut router, typed('(', KeyModifiers::default())),
        (KeyOutcome::Consumed, Some("（".to_owned()), None)
    );
    let english = KeyModifiers {
        english_mode: true,
        ..KeyModifiers::default()
    };
    // 总开关关着时，英文子开关也不生效
    assert_eq!(
        press(&mut router, typed('(', english)),
        (KeyOutcome::Passthrough, None, None)
    );

    config.general.pair_punctuation = true;
    let mut router = Router::new(
        Engine::new(Dictionary::parse("你\tni\t9000\n").unwrap()),
        RouterConfig::from(&config),
    );
    router.handle(ClientMessage::OpenSession {
        session: SessionId(1),
        app: None,
        protocol: PROTOCOL_VERSION,
    });
    assert_eq!(
        press(&mut router, typed('(', english)),
        (
            KeyOutcome::Consumed,
            Some("()".to_owned()),
            Some(CaretEdit::Back(1))
        )
    );
}

#[test]
fn single_backspace_right_after_pair_requests_delete_pair_once() {
    let mut router = router();
    let chinese = KeyModifiers::default();
    assert_eq!(
        press(&mut router, typed('(', chinese)),
        (
            KeyOutcome::Consumed,
            Some("（）".to_owned()),
            wrap_back('（', '）')
        )
    );
    // 自动重复退格不触发双删
    let repeat_back = KeyEvent::new(0x08, None, chinese).with_repeat(true);
    assert_eq!(
        press(&mut router, repeat_back),
        (KeyOutcome::Passthrough, None, None)
    );
    // 单次退格：放行退格本身，同时让 DLL 核对/短窗口删掉补上的右半边
    let back = KeyEvent::new(0x08, None, chinese);
    assert_eq!(
        press(&mut router, back),
        (
            KeyOutcome::Passthrough,
            None,
            Some(CaretEdit::DeletePair {
                opener: '（',
                closer: '）',
            })
        )
    );
    // 再按一次退格不再双删
    assert_eq!(
        press(&mut router, back),
        (KeyOutcome::Passthrough, None, None)
    );
    // 中间打过字后退格不再双删
    press(&mut router, typed('(', chinese));
    press(&mut router, typed('1', chinese));
    assert_eq!(
        press(&mut router, back),
        (KeyOutcome::Passthrough, None, None)
    );
}

#[test]
fn selection_wrap_left_half_uses_chinese_pair_and_right_half_uses_ascii() {
    let mut first = router();
    let chinese = KeyModifiers::default();
    assert_eq!(
        press(&mut first, typed('(', chinese)),
        (
            KeyOutcome::Consumed,
            Some("（）".to_owned()),
            wrap_back('（', '）')
        )
    );
    assert_eq!(
        press(&mut first, typed('"', chinese)),
        (
            KeyOutcome::Consumed,
            Some("“”".to_owned()),
            wrap_back('“', '”')
        )
    );
    // 没有配对的右半边：中文全角照常转，但有选区时用 ASCII 对包起来
    let mut fresh = router();
    assert_eq!(
        press(&mut fresh, typed(']', chinese)),
        (
            KeyOutcome::Consumed,
            Some("】".to_owned()),
            Some(CaretEdit::WrapOrPlain {
                open: '[',
                close: ']'
            })
        )
    );
    assert_eq!(
        press(&mut fresh, typed('>', chinese)),
        (
            KeyOutcome::Consumed,
            Some("》".to_owned()),
            Some(CaretEdit::WrapOrPlain {
                open: '<',
                close: '>'
            })
        )
    );
}

#[test]
fn selection_wrap_resets_after_dll_reports_wrap_and_skips_ides_and_old_dlls() {
    // 包裹完成后 DLL 报回来：Server 清掉乐观记下的成对状态；下一键引号重新从左引号开始。
    let mut router = router();
    let chinese = KeyModifiers::default();
    press(&mut router, typed('"', chinese));
    router.handle(ClientMessage::SelectionWrapped {
        session: SessionId(1),
    });
    assert_eq!(
        press(&mut router, typed('"', chinese)),
        (
            KeyOutcome::Consumed,
            Some("“”".to_owned()),
            wrap_back('“', '”')
        )
    );

    // IDE 不包裹，按原来的普通成对路径走
    let mut ide = router_with_app(Some("Code.exe"), PROTOCOL_VERSION);
    assert_eq!(
        press(&mut ide, typed('(', chinese)),
        (
            KeyOutcome::Consumed,
            Some("（）".to_owned()),
            Some(CaretEdit::Back(1))
        )
    );
    // 旧 DLL 不认识新 CaretEdit 变体：Server 仍只回旧的普通成对编辑
    let mut old = router_with_app(Some("notepad.exe"), PROTOCOL_VERSION - 1);
    assert_eq!(
        press(&mut old, typed('(', chinese)),
        (
            KeyOutcome::Consumed,
            Some("（）".to_owned()),
            Some(CaretEdit::Back(1))
        )
    );
}
