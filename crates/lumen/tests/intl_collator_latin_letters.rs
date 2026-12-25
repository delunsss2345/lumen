#![cfg(feature = "intl")]

use lumen::{bytecode::Tier, Completion, Engine};

// Expected values come from Node 24 (ICU), not from Lumen's output.
#[test]
fn collator_orders_non_decomposing_latin_letters_like_node() {
    let script = r#"
        function expect(actual, expected) {
          if (actual !== expected) throw new Error(JSON.stringify(actual) + " !== " + JSON.stringify(expected));
        }
        const sort = (locale, letters, usage) => [...letters].sort(new Intl.Collator(locale, { usage }).compare).join("");
        // The results at the base, accent, case and variant sensitivities.
        const levels = (locale, a, b, usage) => ["base", "accent", "case", "variant"]
          .map((sensitivity) => new Intl.Collator(locale, { usage, sensitivity }).compare(a, b)).join();

        // The root order is the default, also for languages that resolve to en.
        for (const locale of [undefined, "en", "de", "pt", "nl", "ko", "fr-CA", "he", "xx"])
          for (const usage of ["sort", "search"]) expect(sort(locale, "zßtsaøł", usage), "ałøsßtz");
        expect(sort("en", "øœþðłßæđıŧħŋĸĳŉ"), "æđðħĳıłŋøœĸßŧþŉ");
        expect(levels("en", "ß", "ss"), "0,1,0,1");
        expect(levels("en", "ſ", "s"), "0,1,0,1");
        expect(levels("en", "ł", "l"), "0,1,0,1");
        expect(levels("en", "ĳ", "ij"), "0,0,0,1");
        expect(levels("en", "æ", "Æ"), "0,0,-1,-1");

        // Languages that move some of the letters.
        expect(sort("sv", "zöäæåøa"), "azåäæöø");
        expect(levels("sv", "ü", "y"), "0,1,0,1");
        // CLDR's Swedish thorn is a th expansion with a distinct tertiary weight on the t.
        for (const usage of ["sort", "search"]) {
          for (const locale of ["sv", "sv-SE", "sv-FI"]) {
            expect(levels(locale, "þ", "th", usage), "0,0,0,1");
            expect(levels(locale, "Þ", "TH", usage), "0,0,0,1");
            expect(levels(locale, "aþr", "aths", usage), "-1,-1,-1,-1");
            expect(levels(locale, "éþ", "e\u0301th", usage), "0,0,0,1");
            const words = ["þ", "TH", "tH", "Þ", "th", "Th"];
            for (const [caseFirst, result] of [["lower", "th,tH,þ,Th,TH,Þ"], ["upper", "TH,Th,Þ,tH,th,þ"]]) {
              expect([...words].sort(new Intl.Collator(locale, {usage, caseFirst}).compare).join(), result);
            }
          }
        }
        for (const locale of ["sv-u-co-eor", "sv-u-co-emoji"]) {
          expect(levels(locale, "þ", "th", "sort"), "1,1,1,1");
          expect(levels(locale, "þ", "th", "search"), "0,0,0,1");
        }
        expect(levels("en", "þ", "th"), "1,1,1,1");
        expect(sort("es", "oñn"), "nño");
        expect(sort("pl", "złlmżźŀ"), "lŀłmzźż");
        expect(levels("pl", "ł", "l", "search"), "0,1,0,1");
        expect(levels("ca", "ŀ", "lz", "search"), "1,1,1,1");
        expect(levels("ca", "ŀ", "m", "search"), "-1,-1,-1,-1");
        for (const locale of ["hr", "sl", "sr-Latn"]) expect(["đ", "dz", "e"].sort(new Intl.Collator(locale).compare).join(), "dz,đ,e");
        for (const locale of ["da", "nb", "is", "fi"]) expect(sort(locale, "æzb"), "bzæ");
        // The first locale with a known order decides.
        expect(sort(["xx", "sv"], "zöa"), "azö");

        const words = ["a", "ae", "Æ", "ß", "ss", "ſ", "s", "ø", "o", "ö", "ł", "l", "ŀ", "ñ", "nz", "ı", "ĳ", "ij", "þ", "z", "å", "đ"];
        for (const locale of ["en", "sv", "es", "pl", "hr", "da"]) {
          for (const sensitivity of ["base", "accent", "case", "variant"]) {
            const { compare } = new Intl.Collator(locale, { sensitivity });
            const sorted = [...words].sort(compare);
            sorted.forEach((x, i) => sorted.forEach((y, j) => {
              expect(compare(x, y), -compare(y, x));
              if (i < j) expect(compare(x, y) <= 0, true);
            }));
          }
        }
        "passed"
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(script, false).unwrap() {
            Completion::Value(result) => assert_eq!(result, "passed", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

#[test]
fn locale_specific_orders_and_contractions() {
    let source = r#"
        function check(locale, input, expected, options) {
            const got = input.split(' ').sort(new Intl.Collator(locale, options).compare).join(' ');
            if (got !== expected) throw Error(locale + ': ' + got + ' != ' + expected);
        }
        check('da', 'z ß s t ł l æ ø å', 'l ł s ß t z æ ø å');
        check('is', 'z ß s t ð d þ æ ö', 'd ð s ß t z þ æ ö');
        check('fi', 'z ß s t ŋ n å ä ö', 'n ŋ s ß t z å ä ö');
        check('et', 's š z ž t ŧ u õ ä ö ü x', 's š z ž t ŧ u õ ä ö ü x');
        check('lt', 'i į y ł ß z', 'i į y ł ß z');
        check('az', 'x h i ı q k ø', 'h x ı i k q ø');
        check('mt', 'h ħ hz i', 'h hz ħ i');
        check('cy', 'g ng h ł n', 'g ng h ł n');
        check('cs', 'c ch d h i', 'c d h ch i');
        check('ku', 's ß ş t i î ı', 'i î ı s ş ß t', {usage:'search'});
        check('en', 'ƒ f g ǥ ȝ w z ƿ', 'f ƒ g ǥ w ȝ z ƿ');
        const ca = new Intl.Collator('fr-CA', {sensitivity:'accent'});
        if (ca.compare('côte','coté') >= 0 || ca.compare('đ','ð') <= 0) throw Error('fr-CA');
        const en = new Intl.Collator('en');
        if (en.compare('å','ä') >= 0 || en.compare('ŀ','l·') !== 0) throw Error('root');
        if (new Intl.Collator('en',{sensitivity:'case'}).compare('Ł','l·') <= 0) throw Error('case');
        'ok'
    "#;
    match Engine::new().eval(source, false).unwrap() {
        Completion::Value(value) => assert_eq!(value, "ok"),
        Completion::Throw { name, message } => panic!("{name}: {message}"),
    }
}
