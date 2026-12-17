use anchor_lang::prelude::*;

declare_id!("Ja4R2WGFe95ze6UkAmsecPg8MBSjs2GTt8G9hBe5c65");

#[program]
pub mod voting_on_solana {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::handler(ctx)
    }
}

#[account]
#[derive(InitSpace)]  // calculate the size 
pub struct PolAccount{ 
    #[max_len(32)]
    pub poll_name: String, // define a max length for a string variable as anchor calculates the size to pay rent 
    #[max_len(280)]
    pub poll_description: String,
    pub poll_voting_start: u64,
    pub poll_voting_end: u64,
    pub poll_option_index: u64,
}

#[account]
#[derive(InitSpace)]
pub struct CandidateAccount{
    #[max_len(32)]
    pub candidate_name: String,
    pub candidate_votes: u64,
}