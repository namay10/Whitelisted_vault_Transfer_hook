use {
    crate::{
        state::{Vault, Whitelist},
        week1_challange, ID as PROGRAM_ID_PUBKEY,
    },
    anchor_lang::{prelude::msg, AccountDeserialize, InstructionData},
    litesvm::{
        types::{FailedTransactionMetadata, TransactionMetadata},
        LiteSVM,
    },
    litesvm_token::CreateAssociatedTokenAccount,
    solana_address::{address, Address},
    solana_instruction::{account_meta::AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_message::Message,
    solana_native_token::LAMPORTS_PER_SOL,
    solana_program::program_pack::Pack,
    solana_signer::Signer,
    solana_transaction::Transaction,
    spl_token_2022::{extension::StateWithExtensionsOwned, state::Mint},
    std::path::PathBuf,
};
pub static TOKEN_PROGRAM_ID: Address = address!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
fn program_address() -> Address {
    Address::from(PROGRAM_ID_PUBKEY.to_bytes())
}

fn setup() -> (LiteSVM, Keypair, Address) {
    let mut svm = LiteSVM::new();
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 100 * LAMPORTS_PER_SOL)
        .expect("Failed to airdrop SOL to payer");

    let program_id = program_address();
    let so_path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/deploy/week1_challange.so");
    let program_bytes = std::fs::read(&so_path).expect("Failed to read program SO file");
    svm.add_program(program_id, &program_bytes)
        .expect("Failed to add program");

    (svm, payer, program_id)
}

/// Convenience setup that also creates and funds a separate user and mint keypair.
fn setup_with_user_and_mint() -> (LiteSVM, Keypair, Keypair, Keypair, Address) {
    let (mut svm, payer, program_id) = setup();
    let user = Keypair::new();
    let mint_kp = Keypair::new();

    // Fund the user so it can act as a payer/authority in tests that init the mint.
    svm.airdrop(&user.pubkey(), 100 * LAMPORTS_PER_SOL)
        .expect("Failed to airdrop SOL to user");

    (svm, payer, user, mint_kp, program_id)
}

/// Add a user to the whitelist (creates whitelist PDA for that user).
fn setup_add_to_whitelist(
    svm: &mut LiteSVM,
    admin: &Keypair,
    user_pubkey: Address,
    program_id: &Address,
) -> (Address, TransactionMetadata) {
    let whitelist =
        Address::find_program_address(&[b"whitelist", user_pubkey.as_ref()], program_id).0;

    let accounts = vec![
        AccountMeta::new(admin.pubkey(), true),
        AccountMeta::new_readonly(user_pubkey, false),
        AccountMeta::new(whitelist, false),
        AccountMeta::new_readonly(solana_sdk_ids::system_program::ID, false),
    ];

    let ix = Instruction {
        program_id: *program_id,
        accounts,
        data: crate::instruction::AddToWhitelist {}.data(),
    };

    let msg = Message::new(&[ix], Some(&admin.pubkey()));
    let tx = Transaction::new(&[admin], msg, svm.latest_blockhash());
    let tx_meta = svm.send_transaction(tx).expect("add_to_whitelist failed");
    (whitelist, tx_meta)
}

/// Initialize whitelist for a user (same as add in our program - creates PDA).
fn setup_initialize_whitelist(
    svm: &mut LiteSVM,
    admin: &Keypair,
    user_pubkey: &Address,
    program_id: &Address,
) -> (Address, TransactionMetadata) {
    let whitelist =
        Address::find_program_address(&[b"whitelist", user_pubkey.as_ref()], program_id).0;

    let accounts = vec![
        AccountMeta::new(admin.pubkey(), true),
        AccountMeta::new_readonly(*user_pubkey, false),
        AccountMeta::new(whitelist, false),
        AccountMeta::new_readonly(solana_sdk_ids::system_program::ID, false),
    ];

    let ix = Instruction {
        program_id: *program_id,
        accounts,
        data: crate::instruction::InitializeWhitelist {}.data(),
    };

    let msg = Message::new_with_blockhash(&[ix], Some(&admin.pubkey()), &svm.latest_blockhash());
    let tx = Transaction::new(&[admin], msg, svm.latest_blockhash());
    let tx_meta = svm
        .send_transaction(tx)
        .expect("initialize_whitelist failed");
    (whitelist, tx_meta)
}

/// Create Token-2022 mint with transfer hook. User must already have a whitelist PDA.
fn setup_init_mint_token(
    svm: &mut LiteSVM,
    user: &Keypair,
    mint_kp: &Keypair,
    program_id: &Address,
) -> (Address, TransactionMetadata) {
    let whitelist =
        Address::find_program_address(&[b"whitelist", user.pubkey().as_ref()], program_id).0;
    let extra_account_meta_list = Address::find_program_address(
        &[b"extra-account-metas", mint_kp.pubkey().as_ref()],
        program_id,
    )
    .0;

    let accounts = vec![
        AccountMeta::new(user.pubkey(), true),
        AccountMeta::new(mint_kp.pubkey(), true),
        AccountMeta::new(extra_account_meta_list, false),
        AccountMeta::new(whitelist, false),
        AccountMeta::new(solana_sdk_ids::system_program::ID, false),
        AccountMeta::new(TOKEN_PROGRAM_ID, false),
    ];

    let ix = Instruction {
        program_id: *program_id,
        accounts,
        data: crate::instruction::InitMintToken {}.data(),
    };

    let msg = Message::new(&[ix], Some(&user.pubkey()));
    let tx = Transaction::new(&[user, mint_kp], msg, svm.latest_blockhash());
    let tx_meta = svm.send_transaction(tx).expect("init_mint_token failed");
    (mint_kp.pubkey(), tx_meta)
}

/// Initialize vault and vault ATA for the given mint.
fn setup_initialize_vault(
    svm: &mut LiteSVM,
    admin: &Keypair,
    mint: Address,
    payer: &Keypair,
    program_id: &Address,
) -> (Address, TransactionMetadata) {
    let associated_token_program = spl_associated_token_account_interface::program::ID;
    let vault = Address::find_program_address(&[b"vault"], program_id).0;
    CreateAssociatedTokenAccount::new(svm, &payer, &mint)
        .token_program_id(&TOKEN_PROGRAM_ID)
        .owner(&vault)
        .send()
        .expect("create vault ATA");
    let vault_ata = spl_associated_token_account_interface::address::get_associated_token_address_with_program_id(&vault, &mint, &TOKEN_PROGRAM_ID,);

    let accounts = vec![
        AccountMeta::new(admin.pubkey(), true),
        AccountMeta::new(mint, false),
        AccountMeta::new(vault, false),
        AccountMeta::new(vault_ata, false),
        AccountMeta::new_readonly(solana_sdk_ids::system_program::ID, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
        AccountMeta::new_readonly(associated_token_program, false),
    ];

    let ix = Instruction {
        program_id: *program_id,
        accounts,
        data: crate::instruction::InitializeVault {}.data(),
    };

    let msg = Message::new(&[ix], Some(&admin.pubkey()));
    let tx = Transaction::new(&[admin], msg, svm.latest_blockhash());
    let tx_meta = svm.send_transaction(tx).expect("initialize_vault failed");
    (vault, tx_meta)
}

/// Initialize extra account meta list for the transfer hook (per mint).
fn setup_initialize_transfer_hook(
    svm: &mut LiteSVM,
    payer: &Keypair,
    mint: Address,
    program_id: &Address,
) -> (Address, TransactionMetadata) {
    let extra_account_meta_list =
        Address::find_program_address(&[b"extra-account-metas", mint.as_ref()], program_id).0;

    let accounts = vec![
        AccountMeta::new(payer.pubkey(), true),
        AccountMeta::new(extra_account_meta_list, false),
        AccountMeta::new(mint, false),
        AccountMeta::new_readonly(solana_sdk_ids::system_program::ID, false),
    ];

    let ix = Instruction {
        program_id: *program_id,
        accounts,
        data: crate::instruction::InitializeTransferHook {}.data(),
    };

    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &svm.latest_blockhash());
    //msg!("Message Signer Keys: {:?}", msg1.signer_keys());
    let tx = Transaction::new(&[payer], msg, svm.latest_blockhash());
    let tx_meta = svm
        .send_transaction(tx)
        .map_err(|err| {
            msg!("initialize_transfer_hook send_transaction error: {:?}", err);
            err
        })
        .expect("initialize_transfer_hook failed");
    (extra_account_meta_list, tx_meta)
}

/// Deposit: user transfers from user_ata to vault_ata via program (CPI triggers transfer hook).
fn setup_deposit(
    svm: &mut LiteSVM,
    user: &Keypair,
    amount: u64,
    vault: Address,
    vault_ata: Address,
    mint: Address,
    user_ata: Address,
    program_id: &Address,
) -> TransactionMetadata {
    let owner = user.pubkey();
    let extra_account_meta_list =
        Address::find_program_address(&[b"extra-account-metas", mint.as_ref()], program_id).0;
    let whitelist = Address::find_program_address(&[b"whitelist", owner.as_ref()], program_id).0;
    let accounts = vec![
        AccountMeta::new(user.pubkey(), true),         // user
        AccountMeta::new(vault, false),                // vault
        AccountMeta::new(vault_ata, false),            // vault_ata
        AccountMeta::new(mint, false),                 // mint
        AccountMeta::new(user_ata, false),             // user_ata
        AccountMeta::new_readonly(*program_id, false), // transfer_hook_program
        AccountMeta::new_readonly(owner, false),       // owner
        AccountMeta::new_readonly(extra_account_meta_list, false), // extra_account_meta_list
        AccountMeta::new_readonly(whitelist, false),   // whitelist
        AccountMeta::new_readonly(solana_sdk_ids::system_program::ID, false),
        AccountMeta::new_readonly(spl_associated_token_account_interface::program::ID, false),
        // Token-2022 program id (your TOKEN_PROGRAM_ID is Token-2022 in this test)
        AccountMeta::new_readonly(TOKEN_PROGRAM_ID, false),
    ];
    let ix = Instruction {
        program_id: *program_id,
        accounts,
        data: crate::instruction::Deposit { amount }.data(),
    };

    let msg = Message::new(&[ix], Some(&user.pubkey()));
    let tx = Transaction::new(&[user], msg, svm.latest_blockhash());
    svm.send_transaction(tx).expect("deposit failed")
}

// --- Tests ---

#[test]
fn test_add_to_whitelist() {
    let (mut svm, payer, program_id) = setup();
    let user = Keypair::new();

    let (whitelist, _tx) = setup_add_to_whitelist(&mut svm, &payer, user.pubkey(), &program_id);

    let whitelist_account = svm
        .get_account(&whitelist)
        .expect("whitelist account should exist");
    let whitelist_data = Whitelist::try_deserialize(&mut whitelist_account.data.as_ref())
        .expect("deserialize Whitelist");
    assert!(whitelist_data.bump > 0);
}

#[test]
fn test_initialize_whitelist() {
    let (mut svm, payer, program_id) = setup();
    let user = Keypair::new();

    let (whitelist, _tx) =
        setup_initialize_whitelist(&mut svm, &payer, &user.pubkey(), &program_id);

    let whitelist_account = svm
        .get_account(&whitelist)
        .expect("whitelist account should exist");
    let whitelist_data = Whitelist::try_deserialize(&mut whitelist_account.data.as_ref())
        .expect("deserialize Whitelist");
    assert!(whitelist_data.bump > 0);
}

#[test]
fn test_init_mint_token() {
    let (mut svm, payer, user, mint_kp, program_id) = setup_with_user_and_mint();

    setup_initialize_whitelist(&mut svm, &payer, &user.pubkey(), &program_id);

    let (mint, _tx) = setup_init_mint_token(&mut svm, &user, &mint_kp, &program_id);

    let mint_account = svm.get_account(&mint).expect("mint account should exist");
    let mint_state =
        StateWithExtensionsOwned::<Mint>::unpack(mint_account.data).expect("unpack Mint");
    assert_eq!(mint_state.base.decimals, 9);
}

#[test]
fn test_initialize_vault() {
    let (mut svm, payer, user, mint_kp, program_id) = setup_with_user_and_mint();

    setup_initialize_whitelist(&mut svm, &payer, &user.pubkey(), &program_id);
    let (mint, _) = setup_init_mint_token(&mut svm, &user, &mint_kp, &program_id);
    let (vault, _tx) = setup_initialize_vault(&mut svm, &payer, mint, &payer, &program_id);

    let vault_account = svm.get_account(&vault).expect("vault account should exist");
    let vault_data =
        Vault::try_deserialize(&mut vault_account.data.as_ref()).expect("deserialize Vault");
    assert!(vault_data.bump > 0);
    //assert_eq!(vault_data.mint, mint);
}

#[test]
fn test_initialize_transfer_hook() {
    let (mut svm, payer, user, mint_kp, program_id) = setup_with_user_and_mint();

    setup_initialize_whitelist(&mut svm, &payer, &user.pubkey(), &program_id);
    let (mint, _) = setup_init_mint_token(&mut svm, &user, &mint_kp, &program_id);
    let (extra_account_meta_list, _tx) =
        setup_initialize_transfer_hook(&mut svm, &payer, mint, &program_id);

    let account = svm.get_account(&extra_account_meta_list);
    assert!(!account.is_none());
}

#[test]
fn test_deposit() {
    let (mut svm, payer, user, mint_kp, program_id) = setup_with_user_and_mint();

    //setup_initialize_whitelist(&mut svm, &payer, &user.pubkey(), &program_id);
    //let (mint, _) = setup_init_mint_token(&mut svm, &user, &mint_kp, &program_id);
    //setup_initialize_transfer_hook(&mut svm, &payer, mint, &program_id);
    // let (vault, _) = setup_initialize_vault(&mut svm, &payer, mint, &payer, &program_id);
    let (mint, _) = setup_init_mint_token(&mut svm, &user, &mint_kp, &program_id);

    setup_initialize_transfer_hook(&mut svm, &payer, mint, &program_id);

    let (vault, _) = setup_initialize_vault(&mut svm, &payer, mint, &payer, &program_id);

    // whitelist uses vault PDA in your accounts -> initialize after vault exists
    setup_initialize_whitelist(&mut svm, &payer, &user.pubkey(), &program_id);
    let user_ata1 = CreateAssociatedTokenAccount::new(&mut svm, &payer, &mint)
        .token_program_id(&TOKEN_PROGRAM_ID)
        .owner(&user.pubkey())
        .send()
        .expect("create user ATA");

    let user_ata = spl_associated_token_account_interface::address::get_associated_token_address_with_program_id(
        &user.pubkey(),
        &mint,
        &TOKEN_PROGRAM_ID,
    );
    assert_eq!(user_ata, user_ata1);
    let vault_ata = spl_associated_token_account_interface::address::get_associated_token_address_with_program_id(
        &vault,
        &mint,
        &TOKEN_PROGRAM_ID,
    );

    // Create user ATA (Token-2022) and mint tokens into it (mint authority = user from init_mint_token).

    let mint_amount = 20 * LAMPORTS_PER_SOL;
    let mint_to_ix = spl_token_2022_interface::instruction::mint_to_checked(
        &TOKEN_PROGRAM_ID,
        &mint,
        &user_ata,
        &user.pubkey(),
        &[],
        mint_amount,
        9,
    )
    .expect("mint_to_checked");
    let msg = Message::new(&[mint_to_ix], Some(&user.pubkey()));
    let tx = Transaction::new(&[&user], msg, svm.latest_blockhash());
    svm.send_transaction(tx).expect("mint to user");

    let deposit_amount = 5 * LAMPORTS_PER_SOL;
    let vault_ata_address = vault_ata;
    let user_ata_address = user_ata;
    let _tx = setup_deposit(
        &mut svm,
        &user,
        deposit_amount,
        vault,
        vault_ata_address,
        mint,
        user_ata_address,
        &program_id,
    );

    let vault_ata_account = svm
        .get_account(&vault_ata_address)
        .expect("vault ATA should exist");
    // let vault_ata_state =
    //     Acc::try_deserialize(&mut vault_ata_account.data.as_ref()).expect("unpack Account");
    // assert_eq!(vault_ata_state.amount, deposit_amount);
}
