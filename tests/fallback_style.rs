use cosmic_text::{
    fontdb::{self, FaceInfo},
    Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Style,
};

// Most CJK fonts have no italic face, so italic CJK text can only be drawn by falling back to an
// upright font. Noto Sans Hebrew stands in for them here: it only has an upright face, and the
// italic font asked for has no Hebrew.
#[test]
fn italic_text_falls_back_to_an_upright_font() {
    let mut db = fontdb::Database::new();
    db.load_font_data(std::fs::read("fonts/Inter-Regular.ttf").unwrap());
    db.load_font_data(std::fs::read("fonts/NotoSansHebrew.ttf").unwrap());
    let face = |db: &fontdb::Database, family: &str| -> FaceInfo {
        db.faces()
            .find(|face| face.families.iter().any(|(name, _)| name == family))
            .unwrap()
            .clone()
    };

    // Re-register Inter as an italic face, so that the italic text has a font of its own.
    let inter = face(&db, "Inter");
    db.remove_face(inter.id);
    let inter_italic = db.push_face_info(FaceInfo {
        style: Style::Italic,
        ..inter
    });
    let hebrew = face(&db, "Noto Sans Hebrew").id;

    let mut font_system = FontSystem::new_with_locale_and_db("en-US".into(), db);
    let mut buffer = Buffer::new(&mut font_system, Metrics::new(16.0, 20.0));
    let mut buffer = buffer.borrow_with(&mut font_system);
    let text = "Hello \u{05E9}\u{05DC}\u{05D5}\u{05DD}";
    buffer.set_text(
        text,
        Attrs::new()
            .family(Family::Name("Inter"))
            .style(Style::Italic),
        Shaping::Advanced,
    );
    buffer.shape_until_scroll(false);

    let glyphs = buffer
        .layout_runs()
        .flat_map(|run| run.glyphs.iter())
        .map(|glyph| (&text[glyph.start..glyph.end], glyph.font_id, glyph.glyph_id))
        .collect::<Vec<_>>();
    for (cluster, font_id, glyph_id) in glyphs {
        assert_ne!(glyph_id, 0, "{cluster:?} has no glyph");
        let expected = if cluster.is_ascii() {
            inter_italic
        } else {
            hebrew
        };
        assert_eq!(font_id, expected, "{cluster:?} came from the wrong font");
    }
}
