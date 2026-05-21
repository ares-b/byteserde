use thiserror::Error;

#[derive(Error, PartialEq, Debug)]
pub enum BytesSerdeError {
    #[error("Invalid base64 character: '{0}'")]
    InvalidBase64Char(char),
    #[error("Invalid base58 character: '{0}'")]
    InvalidBase58Char(char),

    #[error("Insufficient buffer size")]
    InsufficientBuffer,

    #[error("Invalid data")]
    InvalidData,

    #[error("Encoding Error")]
    EncodingError,

    #[error("Utf8 error: {0}")]
    Utf8Error(#[from] std::str::Utf8Error)
}
