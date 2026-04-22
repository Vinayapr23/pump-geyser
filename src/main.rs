mod config;
mod parser;
use yellowstone_grpc_client::ClientTlsConfig;
use anyhow::Result;
use futures::stream::StreamExt; 
use std::collections::HashMap;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use yellowstone_grpc_client::GeyserGrpcClient;
use yellowstone_grpc_proto::prelude::{
    subscribe_update::UpdateOneof,
    CommitmentLevel, SubscribeRequest, SubscribeRequestFilterTransactions,
};

#[tokio::main]
async fn main() -> Result<()> {
   
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;
    info!("Starting Yellowstone gRPC Snipe Gateway...");

    let mut client_builder = GeyserGrpcClient::build_from_shared(config::GEYSER_URL)?;
    if let Some(token) = config::X_TOKEN {
        client_builder = client_builder.x_token(Some(token))?;
    }

    let tls_config = ClientTlsConfig::new().with_native_roots();
    client_builder = client_builder.tls_config(tls_config)?;
    
    
    let mut client = client_builder.connect().await?;
    info!("Connected to {}", config::GEYSER_URL);


    let mut tx_filter = SubscribeRequestFilterTransactions::default();
    tx_filter.account_include.push(config::PUMP_FUN_PROGRAM_ID.to_string());
    tx_filter.failed = Some(false); // Only give us successful transactions

    let mut filters = HashMap::new();
    filters.insert("pump_fun".to_string(), tx_filter);

    let request = SubscribeRequest {
        transactions: filters,
        commitment: Some(CommitmentLevel::Processed as i32), // <-- Fixed Enum
        ..Default::default()
    };


    let (_subscribe_tx, mut stream) = client.subscribe_with_request(Some(request)).await?;
    info!("Stream open. Listening for launches...");

    while let Some(message_result) = stream.next().await {
        let message = message_result?; // Unwrap the gRPC result safely

 
        
        if let Some(update) = message.update_oneof {
            match update {
                UpdateOneof::Transaction(tx_update) => {
                    
                    parser::process_transaction(tx_update);
                }
                _ => {} // Ignore blocks, slots, and ping messages
            }
        }
    }

    Ok(())
}