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
