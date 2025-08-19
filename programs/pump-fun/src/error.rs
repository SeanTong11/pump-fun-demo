use anchor_lang::prelude::*;

#[error_code]
pub enum PumpFunError {
    #[msg("Unauthorized access")]
    Unauthorized,
    
    #[msg("Token name too long")]
    NameTooLong,
    
    #[msg("Token symbol too long")]
    SymbolTooLong,
    
    #[msg("Invalid URI")]
    InvalidUri,
    
    #[msg("Insufficient SOL balance")]
    InsufficientSolBalance,
    
    #[msg("Insufficient token balance")]
    InsufficientTokenBalance,
    
    #[msg("Slippage tolerance exceeded")]
    SlippageExceeded,
    
    #[msg("Token already graduated")]
    TokenAlreadyGraduated,
    
    #[msg("Token not ready for graduation")]
    TokenNotReadyForGraduation,
    
    #[msg("Invalid curve type")]
    InvalidCurveType,
    
    #[msg("Trading not allowed")]
    TradingNotAllowed,
    
    #[msg("Invalid amount")]
    InvalidAmount,
    
    #[msg("Graduation threshold not met")]
    GraduationThresholdNotMet,
    
    #[msg("Pool creation failed")]
    PoolCreationFailed,
    
    #[msg("Mathematical overflow")]
    MathematicalOverflow,
    
    #[msg("Mathematical underflow")]
    MathematicalUnderflow,
    
    #[msg("Division by zero")]
    DivisionByZero,
    
    #[msg("Invalid fee percentage")]
    InvalidFeePercentage,
    
    #[msg("Token launch not found")]
    TokenLaunchNotFound,
    
    #[msg("Bonding curve not found")]
    BondingCurveNotFound,
}