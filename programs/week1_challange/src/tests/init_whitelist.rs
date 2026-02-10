use anchor_lang::InstructionData;

use super::setup::{init_setup, setup, PROGRAM_ID};
use {
    anchor_lang::prelude::msg,
    litesvm::{types::TransactionMetadata, LiteSVM},
    litesvm_token::CreateAssociatedTokenAccount,
    solana_account::{Account, ReadableAccount},
    solana_address::{address, Address},
    solana_instruction::{account_meta::AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_message::Message,
    solana_native_token::LAMPORTS_PER_SOL,
    solana_sdk_ids::system_program::ID as SYSTEM_PROGRAM_ID,
    solana_signer::Signer,
    solana_transaction::Transaction,
    std::{path::PathBuf, str::FromStr},
};

pub fn init_whitelist() -> TransactionMetadata {
    let (mut program, payer) = setup();
    let (_, _, _, whitelist_pda, _) = init_setup();

    let whitelist_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true), // admin (signer, writable)
            AccountMeta::new(payer.pubkey(), false), // user
            AccountMeta::new(whitelist_pda, false), // whitelist (writable for init)
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false), // system_program
        ],
        data: crate::instruction::InitializeWhitelist {}.data(),
    };

    let message = Message::new(&[whitelist_ix], Some(&payer.pubkey()));
    let recent_blockhash = program.latest_blockhash();

    let transaction = Transaction::new(&[&payer], message, recent_blockhash);

    // Send the transaction and capture the result
    let tx = program.send_transaction(transaction).unwrap();
    tx
}
