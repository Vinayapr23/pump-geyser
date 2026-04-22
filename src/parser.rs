

use crate::config;
use bs58;
use tracing::info;
use yellowstone_grpc_proto::prelude::SubscribeUpdateTransaction;

pub fn process_transaction(tx_update: SubscribeUpdateTransaction) {
    let Some(tx_info) = tx_update.transaction else { return };
    let Some(transaction) = tx_info.transaction else { return };
    let Some(message) = transaction.message else { return };

    let account_keys = message.account_keys;

    for instruction in message.instructions {
        let program_id_index = instruction.program_id_index as usize;
        if program_id_index >= account_keys.len() { continue; }
        
        let program_pubkey = bs58::encode(&account_keys[program_id_index]).into_string();

        if program_pubkey == config::PUMP_FUN_PROGRAM_ID {
            if instruction.data.len() >= 8 {
                
                // Read the first 8 bytes
                let disc: [u8; 8] = instruction.data[0..8].try_into().unwrap_or([0; 8]);
                
                // Check if it matches any of our trade signatures
                let trade_type = match disc {
                    config::BUY_DISC => "BUY",
                    config::SELL_DISC => "SELL",
                    config::BUY_EXACT_IN_DISC => "BUY_EXACT",
                    _ => continue, // Ignore everything else (like creates or metadata updates)
                };

                // According to the IDL, the Mint is always at Index 2 for trades
                if let Some(&mint_account_index) = instruction.accounts.get(2) {
                    let mint_index = mint_account_index as usize;
                    
                    if mint_index < account_keys.len() {
                        let token_mint = bs58::encode(&account_keys[mint_index]).into_string();
                        
                        info!(
                            action = trade_type,
                            mint = %token_mint,
                            "PUMP.FUN TRADE DETECTED!"
                        );
                    }
                }
            }
        }
    }
}