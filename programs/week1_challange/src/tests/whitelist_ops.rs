use anchor_lang::InstructionData;

use super::setup::{init_setup, setup, PROGRAM_ID};
use {
    anchor_lang::prelude::msg,
    litesvm::types::TransactionMetadata,
    solana_address::Address,
    solana_instruction::{account_meta::AccountMeta, Instruction},
    solana_message::Message,
    solana_native_token::LAMPORTS_PER_SOL,
    solana_sdk_ids::system_program::ID as SYSTEM_PROGRAM_ID,
    solana_signer::Signer,
    solana_transaction::Transaction,
};

pub fn add_user_to_whitelist() -> TransactionMetadata {
    let (mut program, payer) = setup();
    // Derive the whitelist PDA for this payer (user == admin here)
    let (_, _, _, whitelist_pda, _) = init_setup();

    let add_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            // admin
            AccountMeta::new(payer.pubkey(), true),
            // user
            AccountMeta::new(payer.pubkey(), false),
            // whitelist PDA (created by this instruction)
            AccountMeta::new(whitelist_pda, false),
            // system program
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        ],
        data: crate::instruction::AddToWhitelist {}.data(),
    };

    let message = Message::new(&[add_ix], Some(&payer.pubkey()));
    let recent_blockhash = program.latest_blockhash();

    let transaction = Transaction::new(&[&payer], message, recent_blockhash);
    let tx = program.send_transaction(transaction).unwrap();

    // let whitelist_account = program
    //     .get_account(&whitelist_pda)
    //     .expect("whitelist account not created");

    tx
}

pub fn remove_user_from_whitelist() -> TransactionMetadata {
    let (mut program, payer) = setup();
    let (_, _, _, whitelist_pda, _) = init_setup();

    // First, add the user to the whitelist so the PDA exists.
    let add_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),  // admin
            AccountMeta::new(payer.pubkey(), false), // user
            AccountMeta::new(whitelist_pda, false),  // whitelist
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false),
        ],
        data: crate::instruction::AddToWhitelist {}.data(),
    };

    let add_msg = Message::new(&[add_ix], Some(&payer.pubkey()));
    let recent_blockhash = program.latest_blockhash();
    let add_tx = Transaction::new(&[&payer], add_msg, recent_blockhash);
    program
        .send_transaction(add_tx)
        .expect("failed to add to whitelist");

    // Now remove the user from the whitelist, which closes the PDA.
    let remove_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),  // admin
            AccountMeta::new(payer.pubkey(), false), // user
            AccountMeta::new(whitelist_pda, false),  // whitelist (will be closed)
        ],
        data: crate::instruction::RemoveFromWhitelist {}.data(),
    };

    let message = Message::new(&[remove_ix], Some(&payer.pubkey()));
    let recent_blockhash = program.latest_blockhash();
    let transaction = Transaction::new(&[&payer], message, recent_blockhash);
    let tx = program.send_transaction(transaction).unwrap();

    // After removal, the whitelist PDA should be gone.
    let maybe_whitelist: Option<solana_account::Account> = program.get_account(&whitelist_pda);
    assert!(
        maybe_whitelist.is_none(),
        "whitelist PDA should be closed after remove_from_whitelist"
    );

    tx
}
