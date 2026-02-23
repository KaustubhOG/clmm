use anchor_lang::prelude::*;

declare_id!("YrESgbCVnikFBPcT6htnn4gfEcZdG1v4WxcUqy4icqo");

#[program]
pub mod clmm {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
