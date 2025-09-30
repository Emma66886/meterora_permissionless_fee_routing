use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Too early for next distribution - must wait 24 hours")]
    TooEarlyForNextDistribution,
    #[msg("Pool configuration would accrue base fees - only quote fees allowed")]
    BaseFeeDetected,
    #[msg("Invalid quote mint for this pool")]
    InvalidQuoteMint,
    #[msg("Payout amount below minimum threshold")]
    PayoutBelowThreshold,
    #[msg("Daily cap exceeded")]
    DailyCExceeded,
}