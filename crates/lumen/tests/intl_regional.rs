#![cfg(feature = "intl")]

use lumen::{Completion, Engine};

fn check(script: &str, expected: &str) {
    match Engine::new().eval(script, false).expect("valid JS") {
        Completion::Value(value) => assert_eq!(value, expected),
        Completion::Throw { name, message } => panic!("{name}: {message}"),
    }
}

#[test]
fn arabic_dual_duration() {
    check(
        r#"new Intl.DurationFormat("ar", {style:"long"}).format({years:1,months:2})"#,
        "سنة وشهران",
    );
}

#[test]
fn regional_separators() {
    check(
        r#"['en-CH','de-AT','fr-CH','pt-CV'].map(locale => {
            const currency = new Intl.NumberFormat(locale,{style:'currency',currency:'CHF'});
            return new Intl.NumberFormat(locale).format(1234567.5) + '/' +
                currency.format(1234567.5);
        }).join('|')"#,
        "1'234'567.5/CHF 1'234'567.50|1 234 567,5/CHF 1.234.567,50|1'234'567,5/1'234'567.50 CHF|1 234 567,5/1 234 567$50 CHF",
    );
}

#[test]
fn long_zone_names() {
    check(
        r#"['Asia/Singapore','Europe/London','Asia/Seoul'].map(timeZone =>
            new Intl.DateTimeFormat('en-US',{timeZone,timeZoneName:'long'})
            .formatToParts(Date.UTC(2026,11,24)).find(p=>p.type==='timeZoneName').value
        ).join('|')"#,
        "Singapore Standard Time|Greenwich Mean Time|Korean Standard Time",
    );
}

#[test]
fn plural_categories_and_ranges() {
    check(
        r#"const p = (locale, opts) => new Intl.PluralRules(locale, opts);
        const out = [];
        for (const [locale, ns] of [
            ['ru',[2,5]], ['he',[2]], ['cs',[2,1.5]], ['ro',[2]],
            ['cy',[0,2,3,6]], ['ar',[0,2,3,11]], ['sr',[2,1.1,21.1]],
            ['it',[1000000]], ['es',[1000000]], ['pt',[1000000]]
        ]) for (const n of ns) out.push(p(locale).select(n));
        for (const n of [2,3,11,12,13,21]) out.push(p('en',{type:'ordinal'}).select(n));
        out.push(p('en',{notation:'compact',maximumFractionDigits:0}).select(1.2),
                 p('pt-PT',{minimumFractionDigits:1}).select(1),
                 p('en').selectRange(0,1), p('ru').selectRange(1,2), p('ro').selectRange(1,2),
                 p('da',{type:'ordinal'}).select(2), p('da').selectRange(0,1),
                 p('tr',{minimumFractionDigits:1}).select(1));
        out.join(' ')"#,
        "few many two few many few zero two few many zero two few many few one one many many many two few other other other one one other other few few other one one",
    );
}

#[test]
fn rounded_units_and_trailing_zeros() {
    check(
        r#"const nf = new Intl.NumberFormat('en',{minimumFractionDigits:2,trailingZeroDisplay:'stripIfInteger'});
        const ru = new Intl.NumberFormat('ru',{style:'unit',unit:'meter',unitDisplay:'long',notation:'scientific'});
        [nf.format(1), nf.format(-1), nf.format(1.5), nf.formatToParts(1).map(p=>p.value).join(''),
         ru.format(1), ru.format(2), ru.format(1000)].join('|')"#,
        "1|-1|1.50|1|1E0 метр|2E0 метра|1E3 метров",
    );
}

#[test]
fn numbering_system_affixes_and_ranges() {
    check(
        r#"const percent = { style: 'percent' }, scientific = { notation: 'scientific' };
        const out = [];
        for (const [locale, options, value] of [
            ['ar', {}, 1234], ['ar-u-nu-arab', {}, 1234], ['ar-u-nu-arab', percent, 0.5],
            ['ar-u-nu-arab', {style:'currency',currency:'EUR',maximumFractionDigits:0}, 5],
            ['ar', {style:'unit',unit:'meter',notation:'compact'}, 1000],
            ['ar-u-nu-arabext', scientific, 10000], ['ckb', scientific, 10000],
            ['en-u-nu-arab', scientific, 10000], ['en-u-nu-arab', {}, 0.5],
            ['de-u-nu-arab', {}, 0.5], ['bn-u-nu-beng', {}, 5], ['fa-u-nu-arabext', {}, 5],
            ['tr', percent, 0.5], ['eu', percent, 0.5], ['fa', percent, 0.5],
            ['de', {style:'percent',notation:'compact'}, 12345]
        ]) {
            const nf = new Intl.NumberFormat(locale, options);
            const text = nf.format(value);
            if (nf.formatToParts(value).map(p=>p.value).join('') !== text) throw Error(locale + ' parts: ' + text);
            out.push(text);
        }
        for (const [l,a,b] of [['de',5,5],['fr',5,5],['ja',5,5],['ja',5,6],['ko',5,6]]) {
            const nf = new Intl.NumberFormat(l);
            const text = nf.formatRange(a,b);
            if (nf.formatRangeToParts(a,b).map(p=>p.value).join('') !== text) throw Error(l + ' range');
            out.push(text);
        }
        out.join('|')"#,
        "1,234|١٬٢٣٤|٥٠٪\u{61c}|\u{200f}٥ €|1 ألف متر|۱×۱۰^۴|١اس٤|١اس٤|٠٫٥|٠٫٥|৫|۵|%50|% 50|۵۰٪|1,2 Mio. %|≈5|≃5|約5|5～6|5~6",
    );
}
