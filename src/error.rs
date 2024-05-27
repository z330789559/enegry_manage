use num_derive::FromPrimitive;
use solana_program::decode_error::DecodeError;
use solana_program::msg;
use solana_program::program_error::{PrintProgramError, ProgramError};
use thiserror::Error;
#[macro_export]
macro_rules! err {
    ( $error:expr ) => {{
        Err($error.into())
    }};
    ( $error:expr, $msg:expr ) => {{
        solana_program::msg!("[ERROR] {}", $msg);
        Err($error.into())
    }};
    ( $error:expr, $msg:literal, $($args:tt)+ ) => {{
        err!($error, &format!($msg, $($args)+))
    }};
}

#[macro_export]
macro_rules! require {
    ( $constraint:expr, $error:expr, $message:expr ) => {
        if !$constraint {
            solana_program::msg!("Constraint failed: {}", $message);
            return Err($error.into());
        }
    };
    ( $constraint:expr, $error:expr, $message:literal, $($args:tt)+ ) => {
        require!( $constraint, $error, format!($message, $($args)+) );
    };
}


#[derive(Error, Clone, Debug, Eq, PartialEq, FromPrimitive)]
pub enum AssetError {
    #[error("invalid  contract owner")]
    InvalidContractOwner,

    #[error("invalid pay token")]
    InvalidPayToken,

    #[error("invalid swap token")]
     DeviceUnStart,
    #[error("invalid swap token")]
    InvalidPoolAccount,

    #[error("device mis error")]
    DeviceMisError,

    #[error("invalid device owner")]
    InvalidDeviceOwner,

    #[error("no can claim reward")]
    NoCanClaimReward





}

impl PrintProgramError for AssetError {
    fn print<E>(&self) {
        msg!("⛔️ {} ({:?})", &self.to_string(), &self);
    }
}

impl From<AssetError> for ProgramError {
    fn from(e: AssetError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

impl<T> DecodeError<T> for AssetError {
    fn type_of() -> &'static str {
        "AssetError"
    }
}
