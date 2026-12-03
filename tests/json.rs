// Test serialization using json
#![cfg(feature = "serde")]

use fontique::GenericFamily;
use kas_text::Vec2;
use kas_text::fonts::{
    FamilyName, FamilySelector, FamilySet, FontSelector, FontSize, FontStyle, FontWeight,
    FontWidth, PxSize,
};
use serde::{de::Deserialize, ser::Serialize};
use std::cmp::PartialEq;
use std::fmt::Debug;
use std::str::FromStr;

fn test<X: Debug + PartialEq + Serialize + for<'a> Deserialize<'a>>(x: X, t: &str) {
    match serde_json::to_string(&x) {
        Ok(text) => assert_eq!(text, t),
        Err(err) => panic!("Ser of '{x:?}' failed: {err}"),
    }

    match serde_json::from_str::<X>(t) {
        Ok(v) => assert_eq!(v, x),
        Err(err) => panic!("Deser of '{t}' failed: {err}"),
    }
}

#[test]
fn vec2() {
    test(Vec2(1.0, 2.0), "[1.0,2.0]");
}

#[test]
fn font() {
    test(FamilyName::Named("abc".to_string()), "\"abc\"");
    test(FamilyName::Generic(GenericFamily::Cursive), "\"cursive\"");

    test(FamilySelector::MATH, "\"math\"");
    test(FamilySelector::SYSTEM_UI, "\"system-ui\"");

    test(FontWidth::CONDENSED, "\"condensed\"");
    test(FontWidth::from_percentage(25.0), "\"25%\"");

    test(FontWeight::BOLD, "\"bold\"");
    test(FontWeight::new(300), "\"300\"");

    test(FontStyle::Normal, "\"normal\"");
    test(FontStyle::Oblique(None), "\"oblique\"");
    test(FontStyle::Oblique(Some(5120)), "\"oblique 20deg\"");

    test(FontSelector::default(), "\"system-ui\"");
    test(
        FontSelector::from(FamilySelector::FANG_SONG),
        "\"fangsong\"",
    );
    test(
        FontSelector {
            family: FamilySelector::SANS_SERIF,
            width: FontWidth::EXPANDED,
            weight: FontWeight::BOLD,
            style: FontStyle::Italic,
        },
        "\"italic bold expanded sans-serif\"",
    );
    test(
        FontSelector {
            family: FamilySelector::MONOSPACE,
            width: FontWidth::from_percentage(175.0),
            weight: FontWeight::MEDIUM,
            style: FontStyle::from_degrees(10.0),
        },
        "\"oblique 10deg 500 175% monospace\"",
    );
    test(
        FontSelector {
            family: FamilySelector::CURSIVE,
            weight: FontWeight::LIGHT,
            ..Default::default()
        },
        "\"300 cursive\"",
    );
}

#[test]
fn family_names() {
    for generic in [
        GenericFamily::Serif,
        GenericFamily::SansSerif,
        GenericFamily::Monospace,
        GenericFamily::Cursive,
        GenericFamily::Fantasy,
        GenericFamily::SystemUi,
        GenericFamily::UiSerif,
        GenericFamily::UiSansSerif,
        GenericFamily::UiMonospace,
        GenericFamily::UiRounded,
        GenericFamily::Emoji,
        GenericFamily::Math,
        GenericFamily::FangSong,
    ] {
        let json = serde_json::to_string(&generic.to_string()).unwrap();
        test(FamilyName::Generic(generic), &json);
    }

    assert_eq!(
        serde_json::from_str::<FamilyName>("\"  SANS-SERIF  \"").unwrap(),
        FamilyName::Generic(GenericFamily::SansSerif)
    );
    test(
        FamilyName::Named("  My \"Font\"  ".to_string()),
        "\"  My \\\"Font\\\"  \"",
    );
    assert_eq!(
        serde_json::from_str::<FamilyName>("\"serif\"").unwrap(),
        FamilyName::Generic(GenericFamily::Serif)
    );
    assert_eq!(
        serde_json::to_string(&FamilyName::Named("serif".into())).unwrap(),
        "\"serif\""
    );
    assert!(serde_json::from_str::<FamilyName>("42").is_err());
    assert!(serde_json::from_str::<FamilyName>("{\"Named\":\"abc\"}").is_err());
}

#[test]
fn family_sets() {
    test(
        std::iter::empty::<FamilyName>().collect::<FamilySet>(),
        "[]",
    );
    test(
        FamilySet::from(FamilyName::Named("Times New Roman".into())),
        "\"Times New Roman\"",
    );
    test(
        FamilySet::from(FamilyName::Generic(GenericFamily::SansSerif)),
        "\"sans-serif\"",
    );
    let set: FamilySet = [
        FamilyName::Named("Times New Roman".into()),
        FamilyName::Generic(GenericFamily::Serif),
        FamilyName::Named("My \"Font\"".into()),
    ]
    .into_iter()
    .collect();
    test(set, "[\"Times New Roman\",\"serif\",\"My \\\"Font\\\"\"]");

    assert_eq!(
        serde_json::from_str::<FamilySet>("[\"SERIF\"]").unwrap(),
        FamilySet::from(FamilyName::Generic(GenericFamily::Serif))
    );
    assert_eq!(
        serde_json::from_str::<FamilySet>("\"  SANS-SERIF  \"").unwrap(),
        FamilySet::from(FamilyName::Generic(GenericFamily::SansSerif))
    );
    assert!(serde_json::from_str::<FamilySet>("123").is_err());
    assert!(serde_json::from_str::<FamilySet>("[\"serif\", 123]").is_err());
}

#[test]
fn px_size() {
    let size = PxSize::from_px(16.0);
    assert_eq!(size.to_string(), "16px");
    assert_eq!(PxSize::from_str("16px"), Ok(size));
    assert_eq!(PxSize::from_str("12pt"), Ok(size));
    assert_eq!(PxSize::from_str("1in"), Ok(size * 6.0));
    assert_eq!(PxSize::from_str("25.4mm"), Ok(size * 6.0));
    assert_eq!(size.scale_by(1.5).dpem(), 24.0);
}

#[test]
fn font_size() {
    let base = PxSize::from_px(16.0);
    assert_eq!(FontSize::from_str("16px"), Ok(base.into()));
    let half = FontSize::Relative(0.5);
    assert_eq!(FontSize::from_str("50%"), Ok(half));
    assert_eq!(half.as_px(base), base * 0.5);
    assert_eq!(half.scale_by(base, 1.5).dpem(), 12.0);
}
