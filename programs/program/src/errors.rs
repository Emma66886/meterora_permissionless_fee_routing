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
    #[msg("Invalid stream account provided")]
    InvalidStreamAccount,
    #[msg("Failed to deserialize Streamflow contract data")]
    StreamflowContractDeserializationError,
    #[msg("Failed to claim fees from honorary position")]
    HonoraryPositionFeeClaimError,
    #[msg("Pool collect fee mode is not quote-only")]
    InvalidCollectFeeMode,
}