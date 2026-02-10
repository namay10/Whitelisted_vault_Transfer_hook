use anchor_lang::InstructionData;

use super::setup::{init_setup, setup, PROGRAM_ID};
use {
    anchor_lang::prelude::msg,
    litesvm::{types::TransactionMetadata, LiteSVM},
    litesvm_token::{
        spl_token::ID as TOKEN_PROGRAM_ID, CreateAssociatedTokenAccount, CreateMint, MintTo,
    },
    solana_account::{Account, ReadableAccount},
    solana_address::{address, Address},
    solana_instruction::{account_meta::AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_message::Message,
    solana_native_token::LAMPORTS_PER_SOL,
    solana_sdk_ids::system_program::ID as SYSTEM_PROGRAM_ID,
    solana_signer::Signer,
    solana_transaction::Transaction,
    spl_associated_token_account_interface,
    std::{path::PathBuf, str::FromStr},
};

pub fn init_vault() -> TransactionMetadata {
    let (mut program, payer) = setup();
    let (
        source_token_account,
        destination_token_account,
        extra_account_meta_list_pda,
        whitelist_pda,
        mint2022,
    ) = init_setup(); //todo:vault pda

    let vault_pda = Address::find_program_address(&[b"vault"], &PROGRAM_ID).0;
    let vault_ata = spl_associated_token_account_interface::address::get_associated_token_address_with_program_id(
        &vault_pda,
        &mint2022.pubkey(),
        &TOKEN_PROGRAM_ID,
    );
    let associated_token_program = spl_associated_token_account_interface::program::ID;
    let vault_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true), // admin (signer, writable)
            AccountMeta::new(mint2022.pubkey(), false), // mint2022 (writable)
            AccountMeta::new(vault_pda, false),     // vault (writable)
            AccountMeta::new(vault_ata, false),     // vault_ata (writable)
            AccountMeta::new_readonly(SYSTEM_PROGRAM_ID, false), // system_program
            AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false), // token_program
            AccountMeta::new_readonly(associated_token_program, false), // associated_token_program
        ],
        data: crate::instruction::InitializeVault {}.data(),
    };

    let message = Message::new(&[vault_ix], Some(&payer.pubkey()));
    let recent_blockhash = program.latest_blockhash();

    let transaction = Transaction::new(&[&payer], message, recent_blockhash);

    // Send the transaction and capture the result
    let tx = program.send_transaction(transaction).unwrap();
    tx
}
