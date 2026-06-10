use iso20022_payment_core::{inspect, validate_basic};

fn main() {
    let xml = include_str!("../fixtures/valid/pain.001.001.03.xml");

    let parsed = inspect(xml).expect("valid ISO 20022 XML");
    println!("Message type: {}", parsed.message_type.full_name);
    println!("Message id: {}", parsed.message_id().unwrap_or("<missing>"));

    let report = validate_basic(xml);
    println!("Valid: {}", report.valid);
    println!("Issues: {}", report.issues.len());
}
