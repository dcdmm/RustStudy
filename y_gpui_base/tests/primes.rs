#[test]
fn count_primes_up_to_one_million() {
    assert_eq!(heavy::count_primes_seq(1_000_000), 78_498);
    assert_eq!(heavy::count_primes_par(1_000_000), 78_498);
}
