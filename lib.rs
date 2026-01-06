use anchor_lang::prelude::*;
use solana_program::hash::hash;

declare_id!("RanDoMq6rUpzXXN672CGhFwE16txSAaqqCJY3QRyEpE");

#[program]
pub mod randomizer {
    use super::*;

    pub fn initialize_randomness(
        ctx: Context<InitializeRandomness>,
        client_seed: String,
        num_values: u8,
    ) -> Result<()> {
        require!(
            num_values >= 1 && num_values <= 100,
            ErrorCode::InvalidNumValues
        );
        require!(client_seed.len() <= 100, ErrorCode::ClientSeedTooLong);
        let clock = Clock::get()?;
        let mut hash_input = Vec::new();
        hash_input.extend_from_slice(&clock.unix_timestamp.to_le_bytes());
        hash_input.extend_from_slice(&clock.slot.to_le_bytes());
        hash_input.extend_from_slice(ctx.accounts.user.key().as_ref());
        hash_input.extend_from_slice(client_seed.as_bytes());
        hash_input.extend_from_slice(&[num_values]);

        let seed = hash(&hash_input);

        let mut values: Vec<u8> = Vec::with_capacity(num_values as usize);
        for i in 0..num_values {
            let mut attr_input = seed.to_bytes().to_vec();
            attr_input.extend_from_slice(&(i as u32).to_le_bytes());
            let attr_hash = hash(&attr_input);
            let value = (attr_hash.to_bytes()[0] % 100) + 1;
            values.push(value);
        }

        let mut commit_input = values;
        commit_input.push(num_values);
        let commitment = hash(&commit_input);

        let state = &mut ctx.accounts.random_state;
        state.client_seed = client_seed.clone();
        state.server_seed_hash = commitment.to_string();
        state.num_values = num_values;

        msg!("client_seed: {}", client_seed);
        msg!("server_seed_hash: {}", state.server_seed_hash);
        msg!("num_values: {}", num_values);

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeRandomness<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + 100 + 64 + 1,
        seeds = [b"random_state", user.key().as_ref()],
        bump
    )]
    pub random_state: Account<'info, RandomState>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct RandomState {
    pub client_seed: String,
    pub server_seed_hash: String,
    pub num_values: u8,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Number of values must be 1-100")]
    InvalidNumValues,
    #[msg("Client seed too long")]
    ClientSeedTooLong,
}
