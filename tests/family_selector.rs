use kas_text::fonts::{FamilyName, FamilySelector, FamilySet, GenericFamily, library};

#[test]
fn try_from_generic() {
    for (generic, selector) in [
        (GenericFamily::Serif, FamilySelector::SERIF),
        (GenericFamily::SansSerif, FamilySelector::SANS_SERIF),
        (GenericFamily::Monospace, FamilySelector::MONOSPACE),
        (GenericFamily::Cursive, FamilySelector::CURSIVE),
        (GenericFamily::SystemUi, FamilySelector::SYSTEM_UI),
        (GenericFamily::Emoji, FamilySelector::EMOJI),
        (GenericFamily::Math, FamilySelector::MATH),
        (GenericFamily::FangSong, FamilySelector::FANG_SONG),
    ] {
        assert_eq!(FamilySelector::try_from_generic(generic), Some(selector));
        assert_eq!(selector.as_generic(), Some(generic));
    }

    for generic in [
        GenericFamily::Fantasy,
        GenericFamily::UiSerif,
        GenericFamily::UiSansSerif,
        GenericFamily::UiMonospace,
        GenericFamily::UiRounded,
    ] {
        assert_eq!(FamilySelector::try_from_generic(generic), None);
    }
}

#[test]
fn select_families() {
    let mut resolver = library().resolver();
    let names = [
        FamilyName::Named("Times New Roman".into()),
        FamilyName::Generic(GenericFamily::Serif),
    ];
    let families: FamilySet = names.clone().into_iter().collect();
    let selector = resolver.select_families(families.clone());
    assert_eq!(resolver.select_families(families), selector);
    assert_eq!(resolver.resolve_families(&selector), names);

    let reversed: FamilySet = names.clone().into_iter().rev().collect();
    let other = resolver.select_families(reversed);
    assert_ne!(other, selector);
    assert_eq!(
        resolver.resolve_families(&other),
        names.into_iter().rev().collect::<Vec<_>>()
    );
    assert_eq!(
        resolver.resolve_families(&FamilySelector::SERIF),
        vec![FamilyName::Generic(GenericFamily::Serif)]
    );
}
