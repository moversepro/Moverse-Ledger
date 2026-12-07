use base64::{engine::general_purpose::STANDARD, Engine};
use litesvm::LiteSVM;
use sha2::{Digest, Sha256};
use solana_address::Address;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_transaction::Transaction;

const SYSTEM_PROGRAM: Address = Address::new_from_array([0; 32]);
const SOL: u64 = 1_000_000_000;
const PROGRAM_ID: Address = Address::new_from_array(moverse_ledger::ID.to_bytes());
const TREASURY: Address = Address::new_from_array(moverse_ledger::constants::TREASURY.to_bytes());

const ACTION_OPEN: u8 = 0;
const ACTION_ZAP: u8 = 3;
const ACTION_REBALANCE: u8 = 4;

const ERR_INVALID_TREASURY: u32 = 6000;
const ERR_ZERO_FEE: u32 = 6001;
const ERR_FEE_TOO_HIGH: u32 = 6002;

struct Entry {
    version: u8,
    action: u8,
    user: Address,
    pool: Address,
    amount: u64,
    fee: u64,
}

fn discriminator(namespace: &str, name: &str) -> [u8; 8] {
    let hash = Sha256::digest(format!("{namespace}:{name}").as_bytes());
    hash[..8].try_into().unwrap()
}

fn setup() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/deploy/moverse_ledger.so"
    );
    svm.add_program_from_file(PROGRAM_ID, path)
        .expect("build the program first: anchor build");
    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), 20 * SOL).unwrap();
    svm.airdrop(&TREASURY, SOL).unwrap();
    (svm, user)
}

fn record_ix(
    user: &Address,
    treasury: &Address,
    pool: Option<&Address>,
    action: u8,
    amount: u64,
    fee: u64,
) -> Instruction {
    let mut data = discriminator("global", "record").to_vec();
    data.push(action);
    data.extend_from_slice(&amount.to_le_bytes());
    data.extend_from_slice(&fee.to_le_bytes());
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*user, true),
            AccountMeta::new(*treasury, false),
            AccountMeta::new_readonly(*pool.unwrap_or(&PROGRAM_ID), false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
        ],
        data,
    }
}

fn note_ix(user: &Address, pool: Option<&Address>, action: u8, amount: u64) -> Instruction {
    let mut data = discriminator("global", "note").to_vec();
    data.push(action);
    data.extend_from_slice(&amount.to_le_bytes());
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new_readonly(*user, true),
            AccountMeta::new_readonly(*pool.unwrap_or(&PROGRAM_ID), false),
        ],
        data,
    }
}

fn send(svm: &mut LiteSVM, user: &Keypair, ix: Instruction) -> Result<Vec<String>, String> {
    let message = Message::new(&[ix], Some(&user.pubkey()));
    let tx = Transaction::new(&[user], message, svm.latest_blockhash());
    svm.send_transaction(tx)
        .map(|meta| meta.logs)
        .map_err(|failed| format!("{:?}", failed.err))
}

fn entry(logs: &[String]) -> Entry {
    let data = logs
        .iter()
        .find_map(|line| line.strip_prefix("Program data: "))
        .map(|encoded| STANDARD.decode(encoded).unwrap())
        .expect("no event in logs");
    assert_eq!(data[..8], discriminator("event", "LedgerEntry"));
    let key = |at: usize| Address::new_from_array(data[at..at + 32].try_into().unwrap());
    let u64_at = |at: usize| u64::from_le_bytes(data[at..at + 8].try_into().unwrap());
    Entry {
        version: data[8],
        action: data[9],
        user: key(10),
        pool: key(42),
        amount: u64_at(74),
        fee: u64_at(82),
    }
}

fn assert_custom(result: Result<Vec<String>, String>, code: u32) {
    let err = result.expect_err("transaction should fail");
    assert!(
        err.contains(&format!("Custom({code})")),
        "unexpected error: {err}"
    );
}

#[test]
fn record_pays_treasury_and_emits_entry() {
    let (mut svm, user) = setup();
    let pool = Keypair::new().pubkey();
    let fee = 3_000_000;
    let before = svm.get_balance(&TREASURY).unwrap();

    let logs = send(
        &mut svm,
        &user,
        record_ix(
            &user.pubkey(),
            &TREASURY,
            Some(&pool),
            ACTION_OPEN,
            2 * SOL,
            fee,
        ),
    )
    .unwrap();

    assert_eq!(svm.get_balance(&TREASURY).unwrap(), before + fee);
    let e = entry(&logs);
    assert_eq!(e.version, 1);
    assert_eq!(e.action, ACTION_OPEN);
    assert_eq!(e.user, user.pubkey());
    assert_eq!(e.pool, pool);
    assert_eq!(e.amount, 2 * SOL);
    assert_eq!(e.fee, fee);
}

#[test]
fn record_without_pool_uses_default_key() {
    let (mut svm, user) = setup();
    let logs = send(
        &mut svm,
        &user,
        record_ix(&user.pubkey(), &TREASURY, None, ACTION_ZAP, SOL, 1_000_000),
    )
    .unwrap();
    assert_eq!(entry(&logs).pool, Address::default());
}

#[test]
fn record_rejects_other_treasury() {
    let (mut svm, user) = setup();
    let other = Keypair::new().pubkey();
    svm.airdrop(&other, SOL).unwrap();
    let result = send(
        &mut svm,
        &user,
        record_ix(&user.pubkey(), &other, None, ACTION_OPEN, SOL, 1_000_000),
    );
    assert_custom(result, ERR_INVALID_TREASURY);
}

#[test]
fn record_rejects_zero_fee() {
    let (mut svm, user) = setup();
    let result = send(
        &mut svm,
        &user,
        record_ix(&user.pubkey(), &TREASURY, None, ACTION_OPEN, SOL, 0),
    );
    assert_custom(result, ERR_ZERO_FEE);
}

#[test]
fn record_rejects_fee_above_cap() {
    let (mut svm, user) = setup();
    let result = send(
        &mut svm,
        &user,
        record_ix(
            &user.pubkey(),
            &TREASURY,
            None,
            ACTION_OPEN,
            SOL,
            10 * SOL + 1,
        ),
    );
    assert_custom(result, ERR_FEE_TOO_HIGH);
}

#[test]
fn note_emits_entry_without_payment() {
    let (mut svm, user) = setup();
    let pool = Keypair::new().pubkey();
    let before = svm.get_balance(&TREASURY).unwrap();

    let logs = send(
        &mut svm,
        &user,
        note_ix(&user.pubkey(), Some(&pool), ACTION_REBALANCE, 5 * SOL),
    )
    .unwrap();

    assert_eq!(svm.get_balance(&TREASURY).unwrap(), before);
    let e = entry(&logs);
    assert_eq!(e.action, ACTION_REBALANCE);
    assert_eq!(e.pool, pool);
    assert_eq!(e.amount, 5 * SOL);
    assert_eq!(e.fee, 0);
}
