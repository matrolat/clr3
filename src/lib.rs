mod pb;
use bs58;
use substreams_solana::pb::sf::solana::r#type::v1::Block;
use crate::pb::transfers::{Transfer, Transfers, JsonOutput};

// Helper function (not a handler)
fn extract_transfers(block: Block) -> Vec<Transfer> {
    let mut out = vec![];
    for tx in block.transactions {
        let msg = tx.transaction.as_ref().unwrap().message.as_ref().unwrap();
        for inst in &msg.instructions {
            let program_id =
                bs58::encode(&msg.account_keys[inst.program_id_index as usize]).into_string();
            
            // System Program
            if program_id == "11111111111111111111111111111111" {
                // instruction type
                if inst.data.len() >= 12 {
                    let instruction = u32::from_le_bytes(inst.data[0..4].try_into().unwrap());
                    // 2 = transfer
                    if instruction == 2 {
                        // Check bounds before accessing accounts
                        if inst.accounts.len() >= 2 {
                            let from_idx = inst.accounts[0] as usize;
                            let to_idx = inst.accounts[1] as usize;
                            
                            // Check if indices are valid
                            if from_idx < msg.account_keys.len() && to_idx < msg.account_keys.len() {
                                let from = bs58::encode(&msg.account_keys[from_idx]).into_string();
                                let to = bs58::encode(&msg.account_keys[to_idx]).into_string();
                                let amount = u64::from_le_bytes(
                                    inst.data[4..12].try_into().unwrap()
                                );
                                out.push(Transfer { from, to, amount });
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

#[substreams::handlers::map]
fn map_transfers(block: Block) -> Result<Transfers, substreams::errors::Error> {
    let transfers = extract_transfers(block);
    Ok(Transfers { transfers })
}

#[substreams::handlers::map]
fn map_transfers_json(block: Block) -> Result<JsonOutput, substreams::errors::Error> {
    let transfers = extract_transfers(block);
    
    let json_array: Vec<String> = transfers.iter()
        .map(|t| format!(r#"{{"from": "{}", "to": "{}", "amount": {}}}"#, t.from, t.to, t.amount))
        .collect();
    
    Ok(JsonOutput {
        json: format!("[{}]", json_array.join(","))
    })
}