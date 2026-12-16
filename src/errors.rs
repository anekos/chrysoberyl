
use std::io;
use std::sync::mpsc::SendError;

use thiserror::Error;



pub type AppResult<T> = Result<T, AppError>;
pub type AppResultU = Result<(), AppError>;



#[derive(Error, Debug)]
pub enum AppError {
    #[error("{0}: {1}")]
    File(&'static str, String),
    #[error("{0}")]
    Fixed(&'static str),
    #[error("Invalid value: {0}")]
    InvalidValue(String),
    #[error("Invalid value: {0} ({1})")]
    InvalidValueWithReason(String, String),
    #[error("IO Error: {0}")]
    Io(io::Error),
    #[error("`{0}` is not supported")]
    NotSupported(&'static str),
    #[error("{0}")]
    OperationParser(ParsingError),
    #[error("Overflow")]
    Overflow,
    #[error("Not a number: {0}")]
    ParseInt(std::num::ParseIntError),
    #[error("Channel send error")]
    SendError,
    #[error("{0}")]
    Standard(String),
    #[error("Timer `{0}` is not found")]
    TimerNotFound(String),
    #[error("`{0}` is undefined operation")]
    UndefinedOperation(String),
}


#[derive(Error, Debug, PartialEq)]
pub enum ParsingError {
    #[error("`{0}` is not operation")]
    NotOperation(String),
    #[error("`{0}` is invalid argument")]
    InvalidArgument(String),
    #[error("{0}")]
    Fixed(&'static str),
    #[error("Too few arguments")]
    TooFewArguments,
}

// impl Error {
//     pub fn new(inner: Context<ErrorKind>) -> Error {
//         Error { inner }
//     }
//
//     pub fn kind(&self) -> &ErrorKind {
//         self.inner.get_context()
//     }
// }


macro_rules! define_error {
    ($source:ty, $kind:ident) => {
        impl From<$source> for AppError {
            fn from(error: $source) -> AppError {
                AppError::$kind(error)
            }
        }
    }
}

macro_rules! define_std_error {
    ($source:ty) => {
        impl From<$source> for AppError {
            fn from(error: $source) -> AppError {
                AppError::Standard(s!(error))
            }
        }
    }
}


define_error!(io::Error, Io);
define_error!(std::num::ParseIntError, ParseInt);
define_error!(ParsingError, OperationParser);

define_std_error!(String);
define_std_error!(apng_encoder::errors::ApngError);
define_std_error!(cairo::IoError);
define_std_error!(css_color_parser::ColorParseError);
define_std_error!(curl::Error);
define_std_error!(glib::error::Error);
define_std_error!(libarchive::error::ArchiveError);
define_std_error!(std::env::VarError);
define_std_error!(std::string::FromUtf8Error);
define_std_error!(url::ParseError);


impl<T> From<SendError<T>> for AppError {
    fn from(_error: SendError<T>) -> Self {
        AppError::SendError
    }
}

impl From<&'static str> for AppError {
    fn from(error: &'static str) -> Self {
        AppError::Fixed(error)
    }
}

impl From<cairo::Status> for AppError {
    fn from(error: cairo::Status) -> AppError {
        AppError::Standard(d!(error))
    }
}
