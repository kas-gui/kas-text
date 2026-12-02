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

#[test]
fn family_set_iterator() {
    let names = [
        FamilyName::Named("First".into()),
        FamilyName::Generic(GenericFamily::Serif),
        FamilyName::Named("Last".into()),
    ];
    let mut families: FamilySet = names.clone().into_iter().collect();
    assert_eq!(families.size_hint(), (3, Some(3)));
    assert_eq!(families.next(), Some(names[0].clone()));
    assert_eq!(families.size_hint(), (2, Some(2)));
    assert_eq!(families.collect::<Vec<_>>(), names[1..]);

    let mut empty: FamilySet = std::iter::empty().collect();
    assert_eq!(empty.next(), None);
    assert_eq!(empty.next(), None);
}

#[test]
fn family_set_as_selector() {
    let mut resolver = library().resolver();
    let generic = FamilySet::from(FamilyName::Generic(GenericFamily::Serif));
    assert_eq!(generic.try_as_selector(), Some(FamilySelector::SERIF));
    assert_eq!(
        generic.as_selector_with_resolver(&mut resolver),
        FamilySelector::SERIF
    );

    for families in [
        FamilySet::from(FamilyName::Generic(GenericFamily::Fantasy)),
        FamilySet::from(FamilyName::Named("Times New Roman".into())),
        [
            FamilyName::Named("Times New Roman".into()),
            FamilyName::Generic(GenericFamily::Serif),
        ]
        .into_iter()
        .collect(),
        std::iter::empty().collect(),
    ] {
        assert_eq!(families.try_as_selector(), None);
        let selector = families.as_selector_with_resolver(&mut resolver);
        assert_eq!(selector.as_generic(), None);
        assert_eq!(families.as_selector_with_resolver(&mut resolver), selector);
        assert_eq!(
            resolver.resolve_families(&selector),
            families.collect::<Vec<_>>()
        );
    }
}
