// NoRug PAD - draft skeleton, not deployed, not audited
// Goal: launch rules enforced in contracts, not promises.
use anchor_lang::prelude::*;
declare_id!("11111111111111111111111111111111");
#[program]
pub mod norug_pad {
    use super::*;
    pub fn create_launch(_ctx: Context<CreateLaunch>, _name: String, _symbol: String) -> Result<()> { Ok(()) }
    pub fn buy(_ctx: Context<Trade>, _sol_amount: u64) -> Result<()> { Ok(()) }
    pub fn sell(_ctx: Context<Trade>, _token_amount: u64) -> Result<()> { Ok(()) }
    // No withdraw_liquidity instruction by design.
}
#[derive(Accounts)] pub struct CreateLaunch<'info> { #[account(mut)] pub creator: Signer<'info> }
#[derive(Accounts)] pub struct Trade<'info> { #[account(mut)] pub trader: Signer<'info> }
