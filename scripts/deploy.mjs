import { readFileSync } from 'node:fs';
import {
  Connection,
  Keypair,
  PublicKey,
  SystemProgram,
  SYSVAR_CLOCK_PUBKEY,
  SYSVAR_RENT_PUBKEY,
  Transaction,
  TransactionInstruction,
  sendAndConfirmTransaction,
} from '@solana/web3.js';

const fail = (err) => {
  const logs = err?.transactionLogs ?? err?.logs;
  console.log(`::error title=Deploy::${String(err?.message ?? err).split('\n')[0]}${logs ? ` | ${logs.slice(-4).join(' / ')}` : ''}`);
  process.exit(1);
};
process.on('unhandledRejection', fail);
process.on('uncaughtException', fail);

const LOADER = new PublicKey('BPFLoaderUpgradeab1e11111111111111111111111');
const BUFFER_HEADER = 37;
const PROGRAM_SIZE = 36;
const PROGRAMDATA_HEADER = 45;
const CHUNK = 900;
const SEND_INTERVAL_MS = 1100;

const readKey = (path) => Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(path, 'utf8'))));
const payer = readKey(process.env.KEYPAIR);
const program = readKey(process.env.PROGRAM_KEYPAIR);
const binary = readFileSync(process.env.PROGRAM_SO);
const connection = new Connection(process.env.RPC_URL, 'confirmed');

const u32 = (v) => { const b = Buffer.alloc(4); b.writeUInt32LE(v); return b; };
const u64 = (v) => { const b = Buffer.alloc(8); b.writeBigUInt64LE(BigInt(v)); return b; };
const send = (ixs, signers) =>
  sendAndConfirmTransaction(connection, new Transaction().add(...ixs), [payer, ...signers], {
    commitment: 'confirmed',
    maxRetries: 5,
  });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function retry(task, attempts = 10) {
  for (let i = 1; ; i += 1) {
    try {
      return await task();
    } catch (err) {
      if (i >= attempts) throw err;
      const limited = String(err?.message ?? err).includes('429');
      await sleep(limited ? 5000 * i : 1500 * i);
    }
  }
}

const exists = async (key) => (await connection.getAccountInfo(key, 'confirmed')) !== null;

const buffer = Keypair.generate();
const bufferSpace = BUFFER_HEADER + binary.length;
await retry(async () =>
  (await exists(buffer.publicKey)) ||
  send(
    [
      SystemProgram.createAccount({
        fromPubkey: payer.publicKey,
        newAccountPubkey: buffer.publicKey,
        lamports: await connection.getMinimumBalanceForRentExemption(bufferSpace),
        space: bufferSpace,
        programId: LOADER,
      }),
      new TransactionInstruction({
        programId: LOADER,
        keys: [
          { pubkey: buffer.publicKey, isSigner: false, isWritable: true },
          { pubkey: payer.publicKey, isSigner: false, isWritable: false },
        ],
        data: u32(0),
      }),
    ],
    [buffer],
  ),
);
console.log(`buffer ${buffer.publicKey.toBase58()} (${binary.length} bytes)`);

const offsets = [];
for (let offset = 0; offset < binary.length; offset += CHUNK) offsets.push(offset);
let written = 0;
async function write(offset) {
  const bytes = binary.subarray(offset, offset + CHUNK);
  await retry(() =>
    send(
      [
        new TransactionInstruction({
          programId: LOADER,
          keys: [
            { pubkey: buffer.publicKey, isSigner: false, isWritable: true },
            { pubkey: payer.publicKey, isSigner: true, isWritable: false },
          ],
          data: Buffer.concat([u32(1), u32(offset), u64(bytes.length), bytes]),
        }),
      ],
      [],
    ),
  );
  written += 1;
  if (written % 20 === 0 || written === offsets.length) console.log(`written ${written}/${offsets.length}`);
}
for (const offset of offsets) {
  await write(offset);
  await sleep(SEND_INTERVAL_MS);
}

const onChain = (await connection.getAccountInfo(buffer.publicKey, 'confirmed')).data.subarray(BUFFER_HEADER);
if (!onChain.equals(binary)) {
  let at = 0;
  while (at < binary.length && onChain[at] === binary[at]) at += 1;
  throw new Error(`buffer differs from the program binary at byte ${at}`);
}
console.log('buffer verified');

const [programData] = PublicKey.findProgramAddressSync([program.publicKey.toBuffer()], LOADER);
await retry(async () =>
  (await exists(programData)) ||
  send(
    [
      SystemProgram.createAccount({
        fromPubkey: payer.publicKey,
        newAccountPubkey: program.publicKey,
        lamports: await connection.getMinimumBalanceForRentExemption(PROGRAM_SIZE),
        space: PROGRAM_SIZE,
        programId: LOADER,
      }),
      new TransactionInstruction({
        programId: LOADER,
        keys: [
          { pubkey: payer.publicKey, isSigner: true, isWritable: true },
          { pubkey: programData, isSigner: false, isWritable: true },
          { pubkey: program.publicKey, isSigner: false, isWritable: true },
          { pubkey: buffer.publicKey, isSigner: false, isWritable: true },
          { pubkey: SYSVAR_RENT_PUBKEY, isSigner: false, isWritable: false },
          { pubkey: SYSVAR_CLOCK_PUBKEY, isSigner: false, isWritable: false },
          { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
          { pubkey: payer.publicKey, isSigner: true, isWritable: false },
        ],
        data: Buffer.concat([u32(2), u64(binary.length)]),
      }),
    ],
    [program],
  ),
);
console.log(`deployed ${program.publicKey.toBase58()} (programdata ${programData.toBase58()}, header ${PROGRAMDATA_HEADER} bytes)`);
