// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan
// Rust port (modified, 2026) of ukengine from ibus-unikey.
// Original ukengine: Copyright (C) 2000-2005 Pham Kim Long, LGPL-2.0-or-later.

use crate::{Engine, InputMethod, Options};

fn type_telex(input: &str) -> String {
    let mut eng = Engine::new(Options {
        input_method: InputMethod::Telex,
        ..Options::default()
    });
    eng.type_sequence(input)
}

fn type_telex_modern(input: &str) -> String {
    let mut eng = Engine::new(Options {
        input_method: InputMethod::Telex,
        modern_tone: true,
        ..Options::default()
    });
    eng.type_sequence(input)
}

fn type_vni(input: &str) -> String {
    let mut eng = Engine::new(Options {
        input_method: InputMethod::Vni,
        ..Options::default()
    });
    eng.type_sequence(input)
}

#[test]
fn telex_basic_vietnamese_words() {
    let cases = [
        ("vieetj nam", "việt nam"),
        ("tieengs vieetj", "tiếng việt"),
        ("xin chaof", "xin chào"),
        ("camr own", "cảm ơn"),
        ("caamr", "cẩm"),
        ("laapj trinhf", "lập trình"),
        ("mooi truowngf", "môi trường"),
        ("baor maatj", "bảo mật"),
        ("heej ddieeuf hanhf", "hệ điều hành"),
        ("chuyeen nghieepj", "chuyên nghiệp"),
        ("giuwfx ginf", "giữ gìn"),
        ("gieengs", "giếng"),
        ("nghieeng", "nghiêng"),
        ("khucs khuyur", "khúc khuỷu"),
        ("ngoawnf ngoeof", "ngoằn ngoèo"),
        ("dduwowngf phoos", "đường phố"),
        ("nguowif vieetj", "người việt"),
        ("truowngf howpj", "trường hợp"),
        ("nghieen cuwus", "nghiên cứu"),
        ("nguyeexn", "nguyễn"),
        ("huyeefn thoaij", "huyền thoại"),
        ("khuysn khichs", "khuýn khích"),
        ("khuyeen", "khuyên"),
        ("giuwax", "giữa"),
        ("giaso vieen", "giáo viên"),
        ("gioiws thieeuj", "giới thiệu"),
        ("giuwp", "giưp"),
        ("quaanf aos", "quần áo"),
        ("quynhf", "quỳnh"),
        ("quaans", "quấn"),
        ("cuwowif", "cười"),
        ("tuowngf", "tường"),
        ("muowis", "mưới"),
        ("buowir", "bưởi"),
        ("ruowuj", "rượu"),
        ("huowu", "hươu"),
        ("thuowr", "thuở"),
        ("aawn", "ăn"),
        ("baawngf", "bằng"),
        ("traawng", "trăng"),
        ("hoacwj", "hoặc"),
        ("ddawjc bieetj", "đặc biệt"),
        ("ddowij", "đợi"),
        ("dduwngs", "đứng"),
        ("ooi", "ôi"),
        ("owi", "ơi"),
        ("uwf", "ừ"),
        ("yeeu thuowng", "yêu thương"),
        ("kieemr tra", "kiểm tra"),
        ("hoanf thanhf", "hoàn thành"),
        ("xay dungwj", "xay dựng"),
        ("xaay duwngj", "xây dựng"),
    ];

    for (raw, expected) in cases {
        assert_eq!(type_telex(raw), expected, "Telex failed for input `{raw}`");
    }
}

#[test]
fn telex_free_marking_and_delayed_marks() {
    assert_eq!(type_telex("tiengse"), "tiếng");
    assert_eq!(type_telex("vietje"), "việt");
    assert_eq!(type_telex("duongwf"), "dường");
    assert_eq!(type_telex("dduongwf"), "đường");
    assert_eq!(type_telex("truongwf"), "trường");
    assert_eq!(type_telex("nguoifw"), "người");
    assert_eq!(type_telex("hoafn"), "hoàn");
    assert_eq!(type_telex("toasn"), "toán");
    assert_eq!(type_telex("hoas"), "hóa");
}

#[test]
fn telex_tone_style_classic_vs_modern() {
    // Classic (default): hòa, khỏe, thủy
    assert_eq!(type_telex("hoaf"), "hòa");
    assert_eq!(type_telex("khoer"), "khỏe");
    assert_eq!(type_telex("thuyr"), "thủy");

    // Modern: hoà, khoẻ, thuỷ
    assert_eq!(type_telex_modern("hoaf"), "hoà");
    assert_eq!(type_telex_modern("khoer"), "khoẻ");
    assert_eq!(type_telex_modern("thuyr"), "thuỷ");

    // Closed syllables always place tone on 2nd vowel in both styles: toán, hoãn, tuyến
    assert_eq!(type_telex("toans"), "toán");
    assert_eq!(type_telex_modern("toans"), "toán");
    assert_eq!(type_telex("tuyeens"), "tuyến");
    assert_eq!(type_telex_modern("tuyeens"), "tuyến");
}

#[test]
fn telex_double_key_undo() {
    assert_eq!(type_telex("aaa"), "aa");
    assert_eq!(type_telex("eee"), "ee");
    assert_eq!(type_telex("ooo"), "oo");
    assert_eq!(type_telex("ddd"), "dd");
    assert_eq!(type_telex("ass"), "as");
    assert_eq!(type_telex("aff"), "af");
    assert_eq!(type_telex("aww"), "aw");
    assert_eq!(type_telex("oww"), "ow");
    assert_eq!(type_telex("uww"), "uw");
    assert_eq!(type_telex("ww"), "w");
    assert_eq!(type_telex("class"), "class");
    assert_eq!(type_telex("pas"), "pá");
    assert_eq!(type_telex("pass"), "pas");
    assert_eq!(type_telex("passs"), "pass");
}

#[test]
fn telex_standalone_w_and_brackets() {
    assert_eq!(type_telex("w"), "ư");
    assert_eq!(type_telex("W"), "Ư");
    assert_eq!(type_telex("tw"), "tư");
    assert_eq!(type_telex("tww"), "tw");
    assert_eq!(type_telex("["), "ơ");
    assert_eq!(type_telex("]"), "ư");
    assert_eq!(type_telex("{"), "Ơ");
    assert_eq!(type_telex("}"), "Ư");
}

#[test]
fn telex_english_auto_restore_on_word_break() {
    assert_eq!(type_telex("software "), "software ");
    assert_eq!(type_telex("window "), "window ");
    assert_eq!(type_telex("firefox "), "firefox ");
    assert_eq!(type_telex("docker "), "docker ");
    // "rust" is valid Vietnamese ("rút"), whereas invalid VN syllables auto-restore:
    assert_eq!(type_telex("rust "), "rút ");
    assert_eq!(type_telex("linux "), "linux ");
    assert_eq!(type_telex("fedora "), "fedora ");
    assert_eq!(type_telex("ubuntu "), "ubuntu ");
    assert_eq!(type_telex("world!"), "world!");
    assert_eq!(type_telex("struct."), "struct.");
}

#[test]
fn telex_uppercase_and_mixed_case() {
    assert_eq!(type_telex("VIEETJ NAM"), "VIỆT NAM");
    assert_eq!(type_telex("Vieetj Nam"), "Việt Nam");
    assert_eq!(type_telex("DDOONGG"), "ĐÔNGG");
    assert_eq!(type_telex("DDaaj"), "Đậ");
    assert_eq!(type_telex("HAf NOOIJ"), "HÀ NỘI");
    assert_eq!(type_telex("Haf Nooij"), "Hà Nội");
}

#[test]
fn telex_tone_removal_with_z_and_tone_replacement() {
    assert_eq!(type_telex("vieetjz"), "viêt");
    assert_eq!(type_telex("tiengss"), "tiengs");
    assert_eq!(type_telex("hoasf"), "hòa");
    assert_eq!(type_telex("caasj"), "cậ");
}

#[test]
fn telex_backspace_and_tone_reposition() {
    // Type "toán", backspace 'n' -> tone shifts back to 'o' ("toá" -> "tóa") in classic style
    assert_eq!(type_telex("toans\x08"), "tóa");
    // Delete all and retype
    assert_eq!(type_telex("vieetj\x08\x08\x08\x08nam"), "nam");
}

#[test]
fn vni_vietnamese_words() {
    let cases = [
        ("vie6t5 nam", "việt nam"),
        ("tie6ng1 vie6t5", "tiếng việt"),
        ("xin chao2", "xin chào"),
        ("cam3 o7n", "cảm ơn"),
        ("d9u7o7ng2 pho61", "đường phố"),
        ("ngu7o7i2 vie6t5", "người việt"),
        ("a8n co7m", "ăn cơm"),
        ("nguye6n4", "nguyễn"),
        ("hoac85", "hoặc"),
        ("hoa85c", "hoặc"),
        ("d9a85c bie65t", "đặc biệt"),
        ("thuo73", "thuở"),
        ("thu7o73", "thưở"),
        ("ru7o7u5", "rượu"),
        ("d99", "d9"),
        ("a66", "a6"),
        ("a88", "a8"),
        ("o77", "o7"),
        ("a11", "a1"),
    ];

    for (raw, expected) in cases {
        assert_eq!(type_vni(raw), expected, "VNI failed for input `{raw}`");
    }
}

#[test]
fn toggle_enabled_passes_raw_ascii() {
    let mut eng = Engine::new(Options::default());
    assert_eq!(eng.type_sequence("vieetj "), "việt ");
    assert!(!eng.toggle_enabled());
    assert_eq!(eng.type_sequence("vieetj "), "vieetj ");
    assert!(eng.toggle_enabled());
    assert_eq!(eng.type_sequence("nam"), "nam");
}
