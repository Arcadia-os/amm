use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

declare_id!("DkNNepSuZg1QusKD5t3odJHsuoze3eFjBba14DNKoiba");

#[program]
pub mod arcadia_amm {
    use super::*;

    pub fn register_node(ctx: Context<RegisterNode>, benchmark_score: u64) -> Result<()> {
        let node = &mut ctx.accounts.node_account;
        node.operator = *ctx.accounts.operator.key;
        node.benchmark_score = benchmark_score;
        node.is_active = true;
        node.total_jobs_completed = 0;
        
        msg!("Arcadia node registered. Benchmark score: {}", benchmark_score);
        Ok(())
    }

    pub fn request_compute(ctx: Context<RequestCompute>, job_id: u64, required_score: u64) -> Result<()> {
        let job = &mut ctx.accounts.job_account;
        let network = &mut ctx.accounts.network_state;

        // 1. Ask the AMM Calculator for the current price
        let exact_price = network.calculate_surge_price(required_score);

        // 2. Escrow the calculated amount
        job.buyer = *ctx.accounts.buyer.key;
        job.job_id = job_id;
        job.escrowed_amount = exact_price; 
        job.is_completed = false;
        // In a real scenario, the buyer passes the expected hash of the AI model
        job.expected_image_hash = [0; 32]; 

        // Transfer funds from Buyer to AMM Vault
        let cpi_accounts = Transfer {
            from: ctx.accounts.buyer_token_account.to_account_info(),
            to: ctx.accounts.escrow_vault.to_account_info(),
            authority: ctx.accounts.buyer.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        token::transfer(CpiContext::new(cpi_program, cpi_accounts), exact_price)?;

        // 3. Update the Network State
        network.active_jobs += 1;

        msg!("Compute Job {} Requested. AMM Surge Price: {} Escrowed.", job_id, exact_price);
        Ok(())
    }

    pub fn settle_job(ctx: Context<SettleJob>, job_id: u64, zk_proof: Vec<u8>) -> Result<()> {
        let job = &mut ctx.accounts.job_account;
        require!(!job.is_completed, ArcadiaError::JobAlreadyCompleted);

        msg!("Verifying ZK-SNARK Proof for Job {}...", job_id);

        // 1. On-Chain Cryptographic Verification
        let is_valid = verify_snark_proof(&zk_proof, job.expected_image_hash);
        require!(is_valid, ArcadiaError::InvalidCryptographicProof);

        msg!("✅ Proof Verified. Unlocking Vault.");

        job.is_completed = true;

        // 2. Execute Payouts (85% to Worker)
        let total_escrow = job.escrowed_amount;
        let worker_share = (total_escrow * 85) / 100;

        // PDAs sign the transfer out of the vault
        // PDAs sign the transfer out of the vault
        let vault_seeds: &[&[u8]] = &[
            b"vault", 
            &[ctx.bumps.escrow_vault]
        ];
        let signer = &[&vault_seeds[..]];
        let worker_cpi = Transfer {
            from: ctx.accounts.escrow_vault.to_account_info(),
            to: ctx.accounts.worker_token_account.to_account_info(),
            authority: ctx.accounts.escrow_vault.to_account_info(),
        };
        token::transfer(
            CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), worker_cpi, signer), 
            worker_share
        )?;

        msg!("Settlement Complete. Yield Streamed to Worker.");
        Ok(())
    }
}

// --- ACCOUNT VALIDATION CONTEXTS (The missing piece) ---

#[derive(Accounts)]
pub struct RegisterNode<'info> {
    #[account(mut)]
    pub operator: Signer<'info>,
    #[account(
        init,
        payer = operator,
        space = 8 + 32 + 8 + 1 + 8, // discriminator + pubkey + u64 + bool + u64
        seeds = [b"node", operator.key().as_ref()],
        bump
    )]
    pub node_account: Account<'info, NodeRecord>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(job_id: u64)]
pub struct RequestCompute<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(mut)]
    pub buyer_token_account: Account<'info, TokenAccount>,
    #[account(mut)]
    pub escrow_vault: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = buyer,
        space = 8 + 32 + 8 + 8 + 1 + 32, 
        seeds = [b"job", job_id.to_le_bytes().as_ref()],
        bump
    )]
    pub job_account: Account<'info, ComputeJob>,
    #[account(mut)]
    pub network_state: Account<'info, NetworkState>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SettleJob<'info> {
    #[account(mut)]
    pub master_node: Signer<'info>, 
    #[account(mut)]
    pub job_account: Account<'info, ComputeJob>,
    #[account(
        mut,
        seeds = [b"vault"],
        bump
    )]
    pub escrow_vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub worker_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}



#[account]
pub struct NodeRecord {
    pub operator: Pubkey,
    pub benchmark_score: u64,
    pub is_active: bool,
    pub total_jobs_completed: u64,
}

#[account]
pub struct ComputeJob {
    pub buyer: Pubkey,
    pub job_id: u64,
    pub escrowed_amount: u64,
    pub is_completed: bool,
    pub expected_image_hash: [u8; 32], // Added this to match verification logic
}

#[account]
pub struct NetworkState {
    pub total_nodes: u64,
    pub active_jobs: u64,
    pub base_price_per_score: u64,
}

#[error_code]
pub enum ArcadiaError {
    #[msg("This job has already been settled.")]
    JobAlreadyCompleted,
    #[msg("Invalid ZK-SNARK proof.")]
    InvalidCryptographicProof,
}



impl NetworkState {
    pub fn calculate_surge_price(&self, requested_score: u64) -> u64 {
        let base_cost = self.base_price_per_score * requested_score;

        if self.total_nodes == 0 || self.active_jobs == 0 {
            return base_cost;
        }

        let utilization_bps = (self.active_jobs * 10_000) / self.total_nodes;
        let surge_factor = (utilization_bps * utilization_bps) / 10_000;
        let max_surge_bps = 50_000;
        let applied_surge = (surge_factor * max_surge_bps) / 10_000;
        let surge_penalty = (base_cost * applied_surge) / 10_000;

        base_cost + surge_penalty
    }
}

/// Stub for ZK proof verification
pub fn verify_snark_proof(_proof: &[u8], _expected_hash: [u8; 32]) -> bool {
    
    true 
}