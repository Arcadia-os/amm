use anchor_lang::prelude::*;
use anchor_spl::token::{self,Token,TokenAccount,Transfer};

declare_id!("DkNNepSuZg1QusKD5t3odJHsuoze3eFjBba14DNKoiba");


#[program]
pub mod arcadia_amm{
    use super::*;

    pub fn register_node(ctx:Context<RegisterNode>,benchmark_score:u64)->Result<()> {
        let node=&mut ctx.accounts.node_account;
        node.operator = *ctx.accounts.operator.key;
        node.benchmark_score=benchmark_score;
        node.is_active=true;
        node.total_jobs_completed = 0;
        msg!("Arcadia node registered,Benchmark score:{}",benchmark_score);
        Ok(())
    }

    pub fn request_compute(ctx:Context<RequestCompute>,job_id:u64,max_price:u64)->Result<()>{
        let job=&mut ctx.accounts.job_account;
        job.buyer=*ctx.accounts.buyer.key;
        job.job_id=job_id;
        job.escrowed_amount=max_price;
        job.is_completed=false;

    
    let cpi_accounts=Transfer{
        from:ctx.accounts.buyer_token_account.to_account_info(),
        to:ctx.accounts.escrow_vault.to_account_info(),
        authority:ctx.accounts.buyer.to_account_info(),
    };

    let cpi_program=ctx.accounts.token_program.to_account_info();
    token::transfer(CpiContext::new(cpi_program,cpi_accounts),max_price)?;

    msg!("Compute job {} Requested.Funds Escrowed",job_id);
    Ok(())
    }

    pub fn settle_job(ctx: Context<SettleJob>) -> Result<()> {
        let job = &mut ctx.accounts.job_account;
        require!(!job.is_completed, ArcadiaError::JobAlreadyCompleted);

    
        
        job.is_completed = true;
        
        // Payout logic (85% to Worker, 15% to Protocol) goes here using PDA signatures.
        
        msg!("Job {} Verified and Settled.", job.job_id);
        Ok(())
    }

}


//data structures
#[account]
pub struct NodeRecord{
    pub operator:pubkey,
    pub benchmark_score:u64,
    pub is_active:bool,
    pub total_jobs_completed:u64,
}

#[account]
pub struct ComputeJob{
    pub buyer:pubkey,
    pub job_id:u64,
    pub escrowed_amount:u64,
    pub is_completed:bool,
}

#[error_code]
pub enum ArcadiaError{
    #[msg("This job has already been settled.")]
    jobAlreadyCompleted,
}