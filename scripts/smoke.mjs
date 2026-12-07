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
  console.log(`::error title=Smoke test::${String(err?.message ?? err).split('\n')[0]}${logs ? ` | ${logs.slice(-4).join(' / ')}` : ''}`);
  process.exit(1);
};
process.on('unhandledRejection', fail);
process.on('uncaughtException', fail);

const PLATFORM = new PublicKey('BkKQ6hS4nHF1FXbmkTuVB8kK8MKSGgxYtvptWmqGMVRS');
const TREASURY = new PublicKey('2pEKpYafSCj3ZC2Dvuvv7tRZ7PunXpF9Z7NnbaixMFEE');
const SOL = 1_000_000_000n;

const rpc = process.env.RPC_URL ?? 'https://api.devnet.solana.com';
const programId = new PublicKey(process.env.PROGRAM_ID);
const payer = Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(process.env.KEYPAIR, 'utf8'))));
const connection = new Connection(rpc, 'confirmed');
const pause = () => new Promise((r) => setTimeout(r, 1100));

const disc = (ns, name) => createHash('sha256').update(`${ns}:${name}`).digest().subarray(0, 8);
const u8 = (v) => Buffer.from([v]);
const u16 = (v) => { const b = Buffer.alloc(2); b.writeUInt16LE(v); return b; };
const u64 = (v) => { const b = Buffer.alloc(8); b.writeBigUInt64LE(BigInt(v)); return b; };
const meta = (pubkey, isWritable, isSigner = false) => ({ pubkey, isWritable, isSigner });
const link = (sig) => `https://explorer.solana.com/tx/${sig}?cluster=devnet`;

async function send(name, keys, data) {
  await pause();
  const ix = new TransactionInstruction({ programId, keys, data: Buffer.concat(data) });
  const sig = await sendAndConfirmTransaction(connection, new Transaction().add(ix), [payer]);
  const tx = await connection.getTransaction(sig, { commitment: 'confirmed', maxSupportedTransactionVersion: 0 });
  const line = tx.meta.logMessages.find((l) => l.startsWith('Program data: '));
  if (!line) throw new Error(`${name}: no event in logs`);
  console.log(`${name.padEnd(10)} ok  ${link(sig)}`);
  console.log(`::notice title=${name}::${link(sig)}`);
  return Buffer.from(line.slice('Program data: '.length), 'base64');
}

function expect(name, actual, wanted) {
  if (actual !== wanted) throw new Error(`${name}: expected ${wanted}, got ${actual}`);
}

const pool = Keypair.generate().publicKey;
const before = {
  platform: BigInt(await connection.getBalance(PLATFORM)),
  treasury: BigInt(await connection.getBalance(TREASURY)),
};

const fee = 3_000_000n;
const treasuryFee = 1_000_000n;
const entry = await send(
  'record',
  [
    meta(payer.publicKey, true, true),
    meta(PLATFORM, true),
    meta(TREASURY, true),
    meta(pool, false),
    meta(SystemProgram.programId, false),
  ],
  [disc('global', 'record'), u8(0), u64(2n * SOL), u64(fee), u64(treasuryFee)],
);
expect('event', entry.subarray(0, 8).equals(disc('event', 'LedgerEntry')), true);
expect('volume', entry.readBigUInt64LE(74), 2n * SOL);
expect('fee', entry.readBigUInt64LE(82), fee);
expect('platform_fee', entry.readBigUInt64LE(90), fee - treasuryFee);
expect('treasury_fee', entry.readBigUInt64LE(98), treasuryFee);
expect('platform balance', BigInt(await connection.getBalance(PLATFORM)) - before.platform, fee - treasuryFee);
expect('treasury balance', BigInt(await connection.getBalance(TREASURY)) - before.treasury, treasuryFee);

const note = await send(
  'note',
  [meta(payer.publicKey, false, true), meta(pool, false)],
  [disc('global', 'note'), u8(4), u64(5n * SOL)],
);
expect('note fee', note.readBigUInt64LE(82), 0n);

const sub = await send(
  'subscribe',
  [meta(payer.publicKey, true, true), meta(PLATFORM, true), meta(SystemProgram.programId, false)],
  [disc('global', 'subscribe'), u8(1), u16(3), u64(SOL / 100n)],
);
expect('event', sub.subarray(0, 8).equals(disc('event', 'SubscriptionPaid')), true);
expect('price', sub.readBigUInt64LE(44), SOL / 100n);

const payout = new Transaction().add(
  new TransactionInstruction({
    programId,
    keys: [
      meta(payer.publicKey, true, true),
      meta(Keypair.generate().publicKey, true),
      meta(SystemProgram.programId, false),
    ],
    data: Buffer.concat([disc('global', 'payout'), u8(1), u64(SOL / 10n)]),
  }),
);
payout.feePayer = payer.publicKey;
const sim = await connection.simulateTransaction(payout, [payer]);
const rejected = JSON.stringify(sim.value.err ?? '').includes('6001');
expect('payout without treasury signature rejected', rejected, true);
console.log('payout     rejected without the treasury signature');

console.log(`program    https://explorer.solana.com/address/${programId}?cluster=devnet`);
