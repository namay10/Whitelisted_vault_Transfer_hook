use anchor_lang::prelude::*;

use crate::state::Whitelist;

#[derive(Accounts)]
pub struct InitializeWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    ///CHECK: User account to be added to the whitelist
    pub user:UncheckedAccount<'info>,

    #[account(
        init,
        payer = admin,
        //space = 8 + 4+ 1, // 8 bytes for discriminator, 4 bytes for vector length, 1 byte for bump
        space =8+1, // 8 bytes for discriminator, 1 byte for bump
        seeds = [b"whitelist",user.key().as_ref()],
        bump
    )]
    pub whitelist: Account<'info, Whitelist>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeWhitelist<'info> {
    pub fn initialize_whitelist(&mut self, bumps: InitializeWhitelistBumps) -> Result<()> {
        // Initialize the whitelist with an empty address vector
        self.whitelist.set_inner(Whitelist { 
            //address: Vec![]
            bump: bumps.whitelist,
        });

        Ok(())
    }
}