# Single Pool: nobody can rob the next depositor

A Lean 4 proof that no deposit, withdrawal or reward in
[SPL Single Pool](https://github.com/solana-program/single-pool), Solana's stake pool for
one validator, can lower what your pool tokens are worth, and that nobody can rig the
price against the next stake deposit. No `sorry`.
[The short version, with the attack to try](https://undilutable.com/single-pool).

## The theorems

All in [`SinglePool.lean`](SinglePool.lean):

- `deposit_is_safe`: whatever was done to the pool first, a stake deposit is worth at least
  what was put in, less a billionth of the pool and one lamport. In pools without Single Pool's
  1 SOL of locked stake, an attacker can make that rounding loss huge; the file has an example.
- `undilutable`: hold tokens and do nothing. After any run of other people's deposits and
  withdrawals, and any rewards, they are worth at least as many lamports as before.
- `value_never_falls`: the same for the exact price of a token, before rounding.
- `no_free_money`: deposit stake and withdraw straight away, and you get back at most what
  you put in.
- `payout_eq_worth`: "worth" above is exactly what the program's formula pays out.

## What it does not say

- **Depositing SOL instead of stake costs a 1% fee**, which `deposit_is_safe` does not count.
- **Slashing is excluded.** If the pool loses stake, tokens lose value.
- **You may not be able to withdraw at once.** The program can refuse a withdrawal, for example
  when it is too small or too much of the stake is still activating.
- **The instruction handlers are a hand-written model** of `processor.rs`. The stake and token
  programs, accounts and signers are not modelled.
- **Supply near the `u64` limit is excluded**: within 1 SOL of it, the program's sum saturates.
- **Source, not bytecode.** Modelled on commit `f2f03f8`. Nothing here is linked to the
  deployed program.

## Verify it yourself

This needs only [Lean](https://lean-lang.org/install/) 4.36.0. No Mathlib.

```sh
git clone https://github.com/undilutable/single-pool-lean
cd single-pool-lean
lake build SinglePool
```

The build fails if a theorem above uses `sorry` or an axiom beyond Lean's standard ones. Lean
can't tell you whether the model matches the program. For that, read `Pool`, `Op` and
`Pool.step` against `processor.rs`.

To also compare the model with the program's two pricing functions, copied unchanged into
[`difftest/`](difftest/src/single_pool.rs), install [Rust](https://rustup.rs) and run
`./check.sh`. It should end with `360000 cases` and `0 mismatches`. That is testing, not proof.

## Prior work

[Neodyme](https://www.neodyme.io/reports/SPL-Single-Stake-Pool.pdf) audited the program. We
searched for an earlier formal proof and found none; if you know of one, please open an issue.
This is independent of the program's authors, and not an audit.
