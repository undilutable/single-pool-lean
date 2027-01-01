// Copied unchanged from solana-program/single-pool @ f2f03f8bb672099d647756d314f2fc72c2dd7b03,
// program/src/processor.rs (Apache-2.0), where these two functions are private.
fn calculate_deposit_amount(
    pre_token_supply: u64,
    pre_pool_nav: u64,
    user_deposit_amount: u64,
) -> Option<u64> {
    if pre_pool_nav > 0 && pre_token_supply > 0 {
        u64::try_from(
            (user_deposit_amount as u128)
                .checked_mul(pre_token_supply as u128)?
                .checked_div(pre_pool_nav as u128)?,
        )
        .ok()
    } else {
        // this is unreachable for real pools but exists to satisfy unit tests
        Some(user_deposit_amount)
    }
}
fn calculate_withdraw_amount(
    pre_token_supply: u64,
    pre_pool_nav: u64,
    user_tokens_to_burn: u64,
) -> Option<u64> {
    let numerator = (user_tokens_to_burn as u128).checked_mul(pre_pool_nav as u128)?;
    let denominator = pre_token_supply as u128;
    if numerator >= denominator && denominator > 0 {
        u64::try_from(numerator.checked_div(denominator)?).ok()
    } else {
        Some(0)
    }
}
