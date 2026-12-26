use human_format::{Formatter, Scales};

#[test]
fn explicit_map_clamps_to_largest_multiplier() {
    let mut f = Formatter::new();
    f.with_scales(Scales::Time());

    // Choose a suffix that is unknown; with clamp=true this should clamp
    // to the largest explicit multiplier (Gyr -> 1e9 * year_secs)
    let parsed = f.parse_or_clamp("1.0 unknown_suffix", true).unwrap();

    // The largest multiplier in Time() explicit map is Gyr (1e9 * year_secs)
    let year_secs = 365.2425 * 86400.0;
    let gyr = 1.0e9 * year_secs;

    assert_eq!(parsed, 1.0 * gyr);
}

#[test]
fn unit_is_only_removed_once() {
    let mut f = Formatter::new();
    f.with_units("m");

    assert_eq!(f.format(0.005), "5.00 mm");
    assert_eq!(f.try_parse("5.00 mm").unwrap(), 0.005);
    assert_eq!(f.try_parse("5.00 km").unwrap(), 5000.0);
    assert_eq!(f.try_parse("5.00 m").unwrap(), 5.0);
}
