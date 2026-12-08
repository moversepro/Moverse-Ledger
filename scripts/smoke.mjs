import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import {
  Connection,
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  TransactionInstruction,
  sendAndConfirmTransaction,
} from '@solana/web3.js';

const fail = (err) => {
  const logs = err?.transactionLogs ?? err?.logs;
  console.log(`::error title=Smoke test::${String(err?.message ?? err).split('\n')[0]}${logs ? ` | ${logs.slice(-8).join(' / ')}` : ''}`);
  process.exit(1);
};
process.on('unhandledRejection', fail);
process.on('uncaughtException', fail);

const SOL = 1_000_000_000n;
const KIND = { cashback: 0, referral: 1, reward: 2 };

const rpc = process.env.RPC_URL ?? 'https://api.devnet.solana.com';
const programId = new PublicKey(process.env.PROGRAM_ID);
const platform = new PublicKey(process.env.DEVNET_PLATFORM);
const treasury = Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(process.env.KEYPAIR, 'utf8'))));
const connection = new Connection(rpc, 'confirmed');

const pause = () => new Promise((r) => setTimeout(r, 1100));
const disc = (ns, name) => createHash('sha256').update(`${ns}:${name}`).digest().subarray(0, 8);
const u8 = (v) => Buffer.from([v]);
const u16 = (v) => { const b = Buffer.alloc(2); b.writeUInt16LE(v); return b; };
const u64 = (v) => { const b = Buffer.alloc(8); b.writeBigUInt64LE(BigInt(v)); return b; };
const meta = (pubkey, isWritable, isSigner = false) => ({ pubkey, isWritable, isSigner });
const ix = (keys, data) => new TransactionInstruction({ programId, keys, data: Buffer.concat(data) });
const balance = async (key) => BigInt(await connection.getBalance(key, 'confirmed'));
const link = (sig) => `https://explorer.solana.com/tx/${sig}?cluster=devnet`;

function expect(name, actual, wanted) {
  if (actual !== wanted) throw new Error(`${name}: expected ${wanted}, got ${actual}`);
}

async function send(name, instructions, signers) {
  await pause();
  const sig = await sendAndConfirmTransaction(connection, new Transaction().add(...instructions), signers, {
    commitment: 'confirmed',
  });
  const tx = await connection.getTransaction(sig, { commitment: 'confirmed', maxSupportedTransactionVersion: 0 });
  const events = tx.meta.logMessages
    .filter((l) => l.startsWith('Program data: '))
    .map((l) => Buffer.from(l.slice('Program data: '.length), 'base64'));
  console.log(`${name.padEnd(16)} ok  ${link(sig)}`);
  console.log(`::notice title=${name}::${link(sig)}`);
  return events;
}

const recordIx = (user, pool, action, volume, fee, treasuryFee) =>
  ix(
    [
      meta(user, true, true),
      meta(platform, true),
      meta(treasury.publicKey, true),
      meta(pool, false),
      meta(SystemProgram.programId, false),
    ],
    [disc('global', 'record'), u8(action), u64(volume), u64(fee), u64(treasuryFee)],
  );

const payoutIx = (signer, recipient, kind, amount) =>
  ix(
    [meta(signer, true, true), meta(recipient, true), meta(SystemProgram.programId, false)],
    [disc('global', 'payout'), u8(kind), u64(amount)],
  );

// A fresh user wallet, funded by the treasury, so the treasury balance only moves by program transfers.
const user = Keypair.generate();
await send('fund user', [SystemProgram.transfer({ fromPubkey: treasury.publicKey, toPubkey: user.publicKey, lamports: SOL / 20n })], [treasury]);

// record: fee split between the platform wallet and the treasury
const pool = Keypair.generate().publicKey;
const fee = 3_000_000n;
const treasuryFee = 1_000_000n;
const before = { platform: await balance(platform), treasury: await balance(treasury.publicKey) };
const [entry] = await send('record', [recordIx(user.publicKey, pool, 0, 2n * SOL, fee, treasuryFee)], [user]);
expect('LedgerEntry event', entry.subarray(0, 8).equals(disc('event', 'LedgerEntry')), true);
expect('user', new PublicKey(entry.subarray(10, 42)).toBase58(), user.publicKey.toBase58());
expect('pool', new PublicKey(entry.subarray(42, 74)).toBase58(), pool.toBase58());
expect('volume', entry.readBigUInt64LE(74), 2n * SOL);
expect('fee', entry.readBigUInt64LE(82), fee);
expect('platform_fee', entry.readBigUInt64LE(90), fee - treasuryFee);
expect('treasury_fee', entry.readBigUInt64LE(98), treasuryFee);
expect('platform received', (await balance(platform)) - before.platform, fee - treasuryFee);
expect('treasury received', (await balance(treasury.publicKey)) - before.treasury, treasuryFee);

// note: no payment
const [note] = await send(
  'note',
  [ix([meta(user.publicKey, false, true), meta(pool, false)], [disc('global', 'note'), u8(4), u64(5n * SOL)])],
  [user],
);
expect('note fee', note.readBigUInt64LE(82), 0n);

// subscribe: price to the platform wallet
const platformBefore = await balance(platform);
const [sub] = await send(
  'subscribe',
  [
    ix(
      [meta(user.publicKey, true, true), meta(platform, true), meta(SystemProgram.programId, false)],
      [disc('global', 'subscribe'), u8(1), u16(3), u64(SOL / 100n)],
    ),
  ],
  [user],
);
expect('SubscriptionPaid event', sub.subarray(0, 8).equals(disc('event', 'SubscriptionPaid')), true);
expect('price', sub.readBigUInt64LE(44), SOL / 100n);
expect('platform received subscription', (await balance(platform)) - platformBefore, SOL / 100n);

// payout: one referral payment from the treasury
const recipient = Keypair.generate().publicKey;
const [single] = await send('payout', [payoutIx(treasury.publicKey, recipient, KIND.referral, 2_000_000n)], [treasury]);
expect('PayoutMade event', single.subarray(0, 8).equals(disc('event', 'PayoutMade')), true);
expect('payout kind', single[9], KIND.referral);
expect('recipient received', await balance(recipient), 2_000_000n);

// payout split by kind in one transaction, the way the backend pays a withdrawal
const claimant = Keypair.generate().publicKey;
const parts = [
  [KIND.cashback, 3_000_000n],
  [KIND.referral, 2_000_000n],
  [KIND.reward, 1_000_000n],
];
const events = await send(
  'payout by kind',
  parts.map(([kind, amount]) => payoutIx(treasury.publicKey, claimant, kind, amount)),
  [treasury],
);
expect('payout events', events.length, 3);
events.forEach((e, i) => {
  expect(`part ${i} kind`, e[9], parts[i][0]);
  expect(`part ${i} amount`, e.readBigUInt64LE(42), parts[i][1]);
});
expect('claimant received', await balance(claimant), 6_000_000n);

// payout signed by anyone else is rejected
const impostor = Keypair.generate();
const forged = new Transaction().add(payoutIx(impostor.publicKey, Keypair.generate().publicKey, KIND.referral, SOL / 10n));
forged.feePayer = treasury.publicKey;
const sim = await connection.simulateTransaction(forged, [treasury, impostor]);
expect('payout without the treasury signature rejected', JSON.stringify(sim.value.err ?? '').includes('6001'), true);
console.log('payout           rejected without the treasury signature');

console.log(`program          https://explorer.solana.com/address/${programId}?cluster=devnet`);
