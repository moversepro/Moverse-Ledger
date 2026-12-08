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
const PLATFORM: Address = Address::new_from_array(moverse_ledger::constants::PLATFORM.to_bytes());
const TREASURY: Address = Address::new_from_array(moverse_ledger::constants::TREASURY.to_bytes());

const ACTION_OPEN: u8 = 0;
const ACTION_ZAP: u8 = 3;
const ACTION_REBALANCE: u8 = 4;
const PAYOUT_REFERRAL: u8 = 1;

const ERR_INVALID_PLATFORM: u32 = 6000;
const ERR_INVALID_TREASURY: u32 = 6001;
const ERR_ZERO_FEE: u32 = 6002;
const ERR_FEE_TOO_HIGH: u32 = 6003;
const ERR_SHARE_EXCEEDS_FEE: u32 = 6004;
const ERR_MISSING_TREASURY: u32 = 6005;
const ERR_ZERO_AMOUNT: u32 = 6006;

struct Entry {
    version: u8,
    action: u8,
    user: Address,
    pool: Address,
    volume: u64,
    fee: u64,
    platform_fee: u64,
    treasury_fee: u64,
}

fn discriminator(namespace: &str, name: &str) -> [u8; 8] {
    let hash = Sha256::digest(format!("{namespace}:{name}").as_bytes());
    hash[..8].try_into().unwrap()
}

fn setup() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new().with_sigverify(false);
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/deploy/moverse_ledger.so"
    );
    svm.add_program_from_file(PROGRAM_ID, path)
        .expect("build the program first: anchor build");
    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), 20 * SOL).unwrap();
    svm.airdrop(&PLATFORM, SOL).unwrap();
    svm.airdrop(&TREASURY, 50 * SOL).unwrap();
    (svm, user)
}

#[allow(clippy::too_many_arguments)]
fn record_ix(
    user: &Address,
    platform: &Address,
    treasury: Option<&Address>,
    pool: Option<&Address>,
    action: u8,
    volume: u64,
    fee: u64,
    treasury_fee: u64,
) -> Instruction {
    let mut data = vec![1u8]; // one-byte discriminator (lib.rs)
    data.push(action);
    data.extend_from_slice(&volume.to_le_bytes());
    data.extend_from_slice(&fee.to_le_bytes());
    data.extend_from_slice(&treasury_fee.to_le_bytes());
    let treasury_meta = match treasury {
        Some(key) => AccountMeta::new(*key, false),
        None => AccountMeta::new_readonly(PROGRAM_ID, false),
    };
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*user, true),
            AccountMeta::new(*platform, false),
            treasury_meta,
            AccountMeta::new_readonly(*pool.unwrap_or(&PROGRAM_ID), false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
        ],
        data,
    }
}

fn note_ix(user: &Address, pool: Option<&Address>, action: u8, volume: u64) -> Instruction {
    let mut data = vec![2u8]; // one-byte discriminator (lib.rs)
    data.push(action);
    data.extend_from_slice(&volume.to_le_bytes());
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new_readonly(*user, true),
            AccountMeta::new_readonly(*pool.unwrap_or(&PROGRAM_ID), false),
        ],
        data,
    }
}

fn subscribe_ix(user: &Address, plan: u8, months: u16, price: u64) -> Instruction {
    let mut data = discriminator("global", "subscribe").to_vec();
    data.push(plan);
    data.extend_from_slice(&months.to_le_bytes());
    data.extend_from_slice(&price.to_le_bytes());
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*user, true),
            AccountMeta::new(PLATFORM, false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
        ],
        data,
    }
}

fn payout_ix(treasury: &Address, recipient: &Address, kind: u8, amount: u64) -> Instruction {
    let mut data = discriminator("global", "payout").to_vec();
    data.push(kind);
    data.extend_from_slice(&amount.to_le_bytes());
    Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(*treasury, true),
            AccountMeta::new(*recipient, false),
            AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
        ],
        data,
    }
}

fn send(svm: &mut LiteSVM, payer: &Address, ix: Instruction) -> Result<Vec<String>, String> {
    let message = Message::new(&[ix], Some(payer));
    let mut tx = Transaction::new_unsigned(message);
    tx.message.recent_blockhash = svm.latest_blockhash();
    svm.send_transaction(tx)
        .map(|meta| meta.logs)
        .map_err(|failed| format!("{:?}", failed.err))
}

fn event(logs: &[String], name: &str) -> Vec<u8> {
    let data = logs
        .iter()
        .find_map(|line| line.strip_prefix("Program data: "))
        .map(|encoded| STANDARD.decode(encoded).unwrap())
        .expect("no event in logs");
    assert_eq!(data[..8], discriminator("event", name));
    data
}

fn key_at(data: &[u8], at: usize) -> Address {
    Address::new_from_array(data[at..at + 32].try_into().unwrap())
}

fn u64_at(data: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(data[at..at + 8].try_into().unwrap())
}

fn entry(logs: &[String]) -> Entry {
    let data = event(logs, "LedgerEntry");
    Entry {
        version: data[8],
        action: data[9],
        user: key_at(&data, 10),
        pool: key_at(&data, 42),
        volume: u64_at(&data, 74),
        fee: u64_at(&data, 82),
        platform_fee: u64_at(&data, 90),
        treasury_fee: u64_at(&data, 98),
    }
}

fn balance(svm: &LiteSVM, key: &Address) -> u64 {
    svm.get_balance(key).unwrap_or(0)
}

fn assert_custom(result: Result<Vec<String>, String>, code: u32) {
    let err = result.expect_err("transaction should fail");
    assert!(
        err.contains(&format!("Custom({code})")),
        "unexpected error: {err}"
    );
}

#[test]
fn record_splits_fee_and_emits_entry() {
    let (mut svm, user) = setup();
    let pool = Keypair::new().pubkey();
    let (platform_before, treasury_before) = (balance(&svm, &PLATFORM), balance(&svm, &TREASURY));

    let ix = record_ix(
        &user.pubkey(),
        &PLATFORM,
        Some(&TREASURY),
        Some(&pool),
        ACTION_OPEN,
        2 * SOL,
        4_000_000,
        1_000_000,
    );
    let logs = send(&mut svm, &user.pubkey(), ix).unwrap();

    assert_eq!(balance(&svm, &PLATFORM), platform_before + 3_000_000);
    assert_eq!(balance(&svm, &TREASURY), treasury_before + 1_000_000);
    let e = entry(&logs);
    assert_eq!(e.version, 1);
    assert_eq!(e.action, ACTION_OPEN);
    assert_eq!(e.user, user.pubkey());
    assert_eq!(e.pool, pool);
    assert_eq!(e.volume, 2 * SOL);
    assert_eq!(e.fee, 4_000_000);
    assert_eq!(e.platform_fee, 3_000_000);
    assert_eq!(e.treasury_fee, 1_000_000);
}

#[test]
fn record_without_treasury_pays_platform_only() {
    let (mut svm, user) = setup();
    let platform_before = balance(&svm, &PLATFORM);
    let ix = record_ix(
        &user.pubkey(),
        &PLATFORM,
        None,
        None,
        ACTION_ZAP,
        SOL,
        1_000_000,
        0,
    );
    let logs = send(&mut svm, &user.pubkey(), ix).unwrap();

    assert_eq!(balance(&svm, &PLATFORM), platform_before + 1_000_000);
    let e = entry(&logs);
    assert_eq!(e.pool, Address::default());
    assert_eq!(e.treasury_fee, 0);
}

#[test]
fn record_rejects_other_platform() {
    let (mut svm, user) = setup();
    let other = Keypair::new().pubkey();
    svm.airdrop(&other, SOL).unwrap();
    let ix = record_ix(
        &user.pubkey(),
        &other,
        None,
        None,
        ACTION_OPEN,
        SOL,
        1_000_000,
        0,
    );
    assert_custom(send(&mut svm, &user.pubkey(), ix), ERR_INVALID_PLATFORM);
}

#[test]
fn record_rejects_other_treasury() {
    let (mut svm, user) = setup();
    let other = Keypair::new().pubkey();
    svm.airdrop(&other, SOL).unwrap();
    let ix = record_ix(
        &user.pubkey(),
        &PLATFORM,
        Some(&other),
        None,
        ACTION_OPEN,
        SOL,
        2_000_000,
        1_000_000,
    );
    assert_custom(send(&mut svm, &user.pubkey(), ix), ERR_INVALID_TREASURY);
}

#[test]
fn record_rejects_zero_fee() {
    let (mut svm, user) = setup();
    let ix = record_ix(
        &user.pubkey(),
        &PLATFORM,
        None,
        None,
        ACTION_OPEN,
        SOL,
        0,
        0,
    );
    assert_custom(send(&mut svm, &user.pubkey(), ix), ERR_ZERO_FEE);
}

#[test]
fn record_rejects_fee_above_cap() {
    let (mut svm, user) = setup();
    let ix = record_ix(
        &user.pubkey(),
        &PLATFORM,
        None,
        None,
        ACTION_OPEN,
        SOL,
        10 * SOL + 1,
        0,
    );
    assert_custom(send(&mut svm, &user.pubkey(), ix), ERR_FEE_TOO_HIGH);
}

#[test]
fn record_rejects_share_above_fee() {
    let (mut svm, user) = setup();
    let ix = record_ix(
        &user.pubkey(),
        &PLATFORM,
        Some(&TREASURY),
        None,
        ACTION_OPEN,
        SOL,
        1_000_000,
        1_000_001,
    );
    assert_custom(send(&mut svm, &user.pubkey(), ix), ERR_SHARE_EXCEEDS_FEE);
}

#[test]
fn record_requires_treasury_for_its_share() {
    let (mut svm, user) = setup();
    let ix = record_ix(
        &user.pubkey(),
        &PLATFORM,
        None,
        None,
        ACTION_OPEN,
        SOL,
        2_000_000,
        1_000_000,
    );
    assert_custom(send(&mut svm, &user.pubkey(), ix), ERR_MISSING_TREASURY);
}

#[test]
fn note_emits_entry_without_payment() {
    let (mut svm, user) = setup();
    let pool = Keypair::new().pubkey();
    let platform_before = balance(&svm, &PLATFORM);

    let ix = note_ix(&user.pubkey(), Some(&pool), ACTION_REBALANCE, 5 * SOL);
    let logs = send(&mut svm, &user.pubkey(), ix).unwrap();

    assert_eq!(balance(&svm, &PLATFORM), platform_before);
    let e = entry(&logs);
    assert_eq!(e.action, ACTION_REBALANCE);
    assert_eq!(e.pool, pool);
    assert_eq!(e.volume, 5 * SOL);
    assert_eq!(e.fee, 0);
}

#[test]
fn subscribe_pays_platform_and_emits_event() {
    let (mut svm, user) = setup();
    let platform_before = balance(&svm, &PLATFORM);

    let ix = subscribe_ix(&user.pubkey(), 1, 3, SOL / 2);
    let logs = send(&mut svm, &user.pubkey(), ix).unwrap();

    assert_eq!(balance(&svm, &PLATFORM), platform_before + SOL / 2);
    let data = event(&logs, "SubscriptionPaid");
    assert_eq!(key_at(&data, 9), user.pubkey());
    assert_eq!(data[41], 1);
    assert_eq!(u16::from_le_bytes([data[42], data[43]]), 3);
    assert_eq!(u64_at(&data, 44), SOL / 2);
}

#[test]
fn subscribe_rejects_zero_price() {
    let (mut svm, user) = setup();
    let ix = subscribe_ix(&user.pubkey(), 1, 3, 0);
    assert_custom(send(&mut svm, &user.pubkey(), ix), ERR_ZERO_AMOUNT);
}

#[test]
fn payout_from_treasury_emits_event() {
    let (mut svm, _) = setup();
    let recipient = Keypair::new().pubkey();

    let ix = payout_ix(&TREASURY, &recipient, PAYOUT_REFERRAL, SOL / 10);
    let logs = send(&mut svm, &TREASURY, ix).unwrap();

    assert_eq!(balance(&svm, &recipient), SOL / 10);
    let data = event(&logs, "PayoutMade");
    assert_eq!(data[9], PAYOUT_REFERRAL);
    assert_eq!(key_at(&data, 10), recipient);
    assert_eq!(u64_at(&data, 42), SOL / 10);
}

#[test]
fn payout_rejects_other_signer() {
    let (mut svm, user) = setup();
    let recipient = Keypair::new().pubkey();
    let ix = payout_ix(&user.pubkey(), &recipient, PAYOUT_REFERRAL, SOL / 10);
    assert_custom(send(&mut svm, &user.pubkey(), ix), ERR_INVALID_TREASURY);
}
