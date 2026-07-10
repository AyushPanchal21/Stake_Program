use anchor_lang::prelude::*;

declare_id!("4Ucc8eVbufi6RxJrWNw7MiDSk4NGzqtzsodLbUkzN61b");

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
