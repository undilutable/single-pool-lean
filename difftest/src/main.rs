//! Runs Single Pool's two pricing functions on edge cases and pseudo-random inputs,
//! printing `fn amount supply nav result` for the Lean model to check.
use std::io::Write;
include!("single_pool.rs");

struct Rng(u64);
impl Rng {
    fn raw(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn next(&mut self) -> u64 {
        const EDGE: [u64; 6] = [0, 1, 2, 100, u64::MAX - 1, u64::MAX];
        match self.raw() % 12 {
            0 => EDGE[(self.raw() % 6) as usize],
            _ => {
                let s = self.raw() % 64;
                self.raw() >> s
            }
        }
    }
}
fn s<T: ToString>(o: Option<T>) -> String {
    o.map_or("none".into(), |v| v.to_string())
}

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for seed in [11400714819323198485, 88172645463325252, 7] {
        let mut r = Rng(seed);
        for _ in 0..60_000 {
            let (a, x, y) = (r.next(), r.next(), r.next());
            // swap sizes near the pool's size, so that many swaps succeed
            let a = if r.raw() % 2 == 0 { a } else { a % y.max(1) };
            writeln!(
                out,
                "tokens {a} {x} {y} {}",
                s(calculate_deposit_amount(x, y, a))
            )
            .unwrap();
            writeln!(
                out,
                "payout {a} {x} {y} {}",
                s(calculate_withdraw_amount(x, y, a))
            )
            .unwrap();
        }
    }
}
