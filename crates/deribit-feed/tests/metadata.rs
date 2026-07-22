use deribit_feed::{parse_hip3_meta, parse_primary_meta, MetadataError};
use deribit_types::QuoteCurrency;
use serde_json::{json, Value};

fn metadata_with_coins(coins: &[&str]) -> Value {
    json!([
        {
            "universe": coins
                .iter()
                .map(|coin| json!({ "name": coin, "szDecimals": 2 }))
                .collect::<Vec<_>>()
        },
        coins.iter().map(|_| json!({})).collect::<Vec<_>>()
    ])
}

#[test]
fn primary_meta_maps_hype_fixture_to_btc_perpetual() {
    let symbols = parse_primary_meta(&metadata_with_coins(&["HYPE"])).unwrap();
    assert_eq!(symbols[0].key.instrument_name, "BTC-PERPETUAL");
    assert_eq!(symbols[0].key.quote, QuoteCurrency::Usd);
}

#[test]
fn hip3_parser_returns_empty_stub() {
    let symbols = parse_hip3_meta(&metadata_with_coins(&["BASED"]), "hyna", 7).unwrap();
    assert!(symbols.is_empty());
}

#[test]
fn malformed_primary_meta_is_rejected() {
    let error = parse_primary_meta(&json!("not-an-array")).unwrap_err();
    assert!(matches!(error, MetadataError::Malformed(_)));
}
