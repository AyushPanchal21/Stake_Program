use anchor_lang::prelude::*;

declare_id!("igrqENQshhruZyrgPa5qQiPS35YSRbWbg53S5DAgP5v");

#[program]
pub mod stake {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
