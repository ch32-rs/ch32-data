//! Compare the device-specific D8 tables with their D8W/D8C siblings.
//! The official D8 startup files contain zero words at the excluded IRQs.
use std::collections::BTreeMap;
use std::path::Path;

fn interrupts(chip: &str) -> BTreeMap<String, u8> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/chips");
    let data = std::fs::read(dir.join(format!("{chip}.yaml"))).unwrap();
    let chip: serde_yaml::Value = serde_yaml::from_slice(&data).unwrap();
    let include = chip["cores"][0]["include_interrupts"].as_str().unwrap();
    serde_yaml::from_slice(&std::fs::read(dir.join(include)).unwrap()).unwrap()
}

#[test]
fn v203_d8_has_no_ble_vectors() {
    let mut d8 = interrupts("CH32V208WBU6");
    assert_eq!(d8.remove("BB"), Some(63));
    assert_eq!(d8.remove("LLE"), Some(64));
    assert_eq!(d8["TIM5"], 65);
    assert_eq!(interrupts("CH32V203RBT6"), d8);
}

#[test]
fn v303_d8_retains_usbfs_between_reserved_ranges() {
    let mut d8 = interrupts("CH32V307VCT6");
    let original = d8.len();
    d8.retain(|_, n| !matches!(*n, 77..=82 | 84..=86));
    assert_eq!(original - d8.len(), 9);
    assert_eq!(d8["OTG_FS"], 83);
    for package in ["CBT6", "RBT6", "RCT6", "VCT6"] {
        assert_eq!(interrupts(&format!("CH32V303{package}")), d8);
    }
}
