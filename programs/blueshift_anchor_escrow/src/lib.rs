use anchor_lang::prelude::*;

declare_id!("Gx6f9v6BfJrtoJpWHQPxXvUNCXXhViCDCdJHSkwVPN3s");

#[program]
pub mod blueshift_anchor_escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
