// The target program 
pub const PUMP_FUN_PROGRAM_ID: &str = "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P"; 

// SHA256("global:create")[..8] - The Anchor discriminator for launching a token
pub const CREATE_DISCRIMINATOR: [u8; 8] = [24, 30, 200, 40, 5, 28, 7, 119];
// The three trade discriminators straight from the IDL
pub const BUY_DISC: [u8; 8] = [102, 6, 61, 18, 1, 218, 235, 234];
pub const SELL_DISC: [u8; 8] = [51, 230, 133, 164, 1, 127, 131, 173];
pub const BUY_EXACT_IN_DISC: [u8; 8] = [56, 252, 116, 8, 158, 223, 205, 95];

// Your dedicated Yellowstone gRPC endpoint
pub const GEYSER_URL: &str = "https://solana-rpc.parafi.tech:10443";

pub const X_TOKEN: Option<&str> = None;