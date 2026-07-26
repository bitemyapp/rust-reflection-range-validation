use range_validate_derive::RangeValidate;

#[derive(Clone, Copy)]
struct Range {
    lo: i32,
    hi: i32,
}

#[derive(RangeValidate)]
struct Config {
    #[range(Range { lo: 1, hi: 65_535 })]
    port: i32,

    #[range(Range { lo: 1, hi: 256 })]
    max_threads: i32,

    #[range(Range {
        lo: 100,
        hi: 30_000,
    })]
    timeout_ms: i32,
}

const VALID_CONFIG: Config = Config {
    port: 1_000,
    max_threads: 50,
    timeout_ms: 20_000,
};

const INVALID_CONFIG: Config = Config {
    port: 0,
    max_threads: 0,
    timeout_ms: 0,
};

const _: () = {
    assert!(VALID_CONFIG.validate());
    assert!(!INVALID_CONFIG.validate());
};

fn main() {
    println!("valid configuration: {}", VALID_CONFIG.validate());
    println!("invalid configuration: {}", INVALID_CONFIG.validate());
}
