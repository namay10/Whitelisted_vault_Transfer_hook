use {
    anchor_lang::prelude::msg,
    litesvm::LiteSVM,
    litesvm_token::CreateAssociatedTokenAccount,
    solana_address::{address, Address},
    solana_keypair::Keypair,
    solana_native_token::LAMPORTS_PER_SOL,
    solana_signer::Signer,
    std::path::PathBuf,
};
pub static PROGRAM_ID: Address = address!("FircrADQ2wgGuvpm8qneNCfKM7o5zoHTWnDQxngpTQ3J");

pub fn setup() -> (LiteSVM, Keypair) {
    let mut program = LiteSVM::new();
    let payer = Keypair::new();
    program
        .airdrop(&payer.pubkey(), 10 * LAMPORTS_PER_SOL)
        .expect("Failed to airdrop SOL to payer");
    let so_path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/deploy/week1_challange.so");
    let program_data = std::fs::read(so_path).expect("Failed to read program SO file");
    program
        .add_program(PROGRAM_ID, &program_data)
        .expect("Failed to add program");

    (program, payer)
}
pub fn init_setup() -> (Address, Address, Address, Address, Keypair) {
    let (mut program, payer) = setup();
    let mint2022 = Keypair::new();

    let source_token_account =
        CreateAssociatedTokenAccount::new(&mut program, &payer, &mint2022.pubkey())
            .owner(&payer.pubkey())
            .send()
            .unwrap();
    msg!("Source Token Account: {}", source_token_account);
    let recipient = Keypair::new();
    let destination_token_account =
        CreateAssociatedTokenAccount::new(&mut program, &payer, &mint2022.pubkey())
            .owner(&recipient.pubkey())
            .send()
            .unwrap();
    msg!("Destination Token Account: {}", destination_token_account);

    let extra_account_meta_list_pda = Address::find_program_address(
        &[b"extra-account-metas", mint2022.pubkey().as_ref()],
        &PROGRAM_ID,
    )
    .0;

    let whitelist_pda =
        Address::find_program_address(&[b"whitelist", payer.pubkey().as_ref()], &PROGRAM_ID).0;
    msg!(
        "Extra Account Meta List PDA: {}",
        extra_account_meta_list_pda
    );
    msg!("Whitelist PDA: {}", whitelist_pda);
    (
        source_token_account,
        destination_token_account,
        extra_account_meta_list_pda,
        whitelist_pda,
        mint2022,
    )
}
