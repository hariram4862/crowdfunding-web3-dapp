use anchor_lang::prelude::*;

declare_id!("8fhs5Jq94jdjhqo1HvZhkfCVFEw9CVZnyi2tao5tWnwK");

#[program]
pub mod crowdfunding_web3_dapp {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
