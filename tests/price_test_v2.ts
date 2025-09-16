import * as anchor from '@coral-xyz/anchor';
import type { Program, BorshCoder, EventParser } from '@coral-xyz/anchor';
import { BN } from 'bn.js';
import { expect } from 'chai';
import type { Pumpfun } from '../target/types/pumpfun';
import { 
  type Connection, 
  Keypair, 
  PublicKey, 
  SystemProgram, 
  LAMPORTS_PER_SOL, 
  SYSVAR_RENT_PUBKEY, 
  type Signer,
  Transaction,
  sendAndConfirmTransaction,
  ComputeBudgetProgram,
} from '@solana/web3.js';
import { 
  createMint, 
  getMint, 
  createAssociatedTokenAccount, 
  getOrCreateAssociatedTokenAccount,
  getAssociatedTokenAddressSync, 
  TOKEN_PROGRAM_ID, 
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createAssociatedTokenAccountInstruction,
  getAssociatedTokenAddress,
  createSyncNativeInstruction,
  createTransferInstruction
} from "@solana/spl-token";

const TOKEN_METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);

const pool_id = Math.floor(new Date().getTime() / 1000).toFixed(0);
const vault = new PublicKey("2w8H6meMDvnwhKsBXwVu4sU1PcXTJEetpuwKDhPSDJ7s");
const dev = new PublicKey("5kexdzjDKPNXQtCtDFQs6FvM9nhoaj8NydrDFWDrj7gX");
const LAUNCH_THRESHOLD = 85;

const sleep = ms => new Promise( res => setTimeout(res, ms));

describe('test price', () => {
  const provider = anchor.AnchorProvider.local("http://127.0.0.1:8899");
  const connection = provider.connection;
  anchor.setProvider(provider);
  const admin = provider.wallet as anchor.Wallet;

  const program = anchor.workspace.Pumpfun as Program<Pumpfun>;
  const programId = anchor.workspace.Pumpfun.programId;

  const sponsor = Keypair.fromSecretKey(Buffer.from(
    [
      59, 173,  81, 194,  31, 216, 180,   6,  62, 238,  35,
      221, 246,  73, 168, 199,   5,   8, 154, 180, 141, 122,
      15,  84,  90,  79,   7,  82,  15, 251, 250, 175,  66,
      12,  49, 152,  40, 178,  60, 139,  58, 210,  29, 178,
      224,  19, 253,  27, 111, 250, 128,   8,  21, 154, 207,
      29,  24, 245, 193,  69,  40, 201, 250, 130
   ]
  ));
  const userA = Keypair.fromSecretKey(Buffer.from(
    [
      122,  68, 230,  48,  59,  91,  99, 220,  83,  80, 242,
      13, 166, 180, 147,  76, 186,  86,  23, 235, 235, 251,
      246, 237,  48,  68, 156,  64,  32,  92, 234, 218, 166,
      76, 191, 171, 162,  98, 198, 121, 139, 145, 250,  25,
      92, 103,  81, 227, 107, 198, 222,  35, 146, 119, 212,
      92, 249,  45, 126, 218,  36, 194, 193, 140
   ]
  ));
  
  const userB = Keypair.fromSecretKey(Buffer.from(
    [
      32, 176, 107,  58, 219, 184, 117,  18, 136,  78, 131,
      46, 147,  63,  31, 175,  45, 214, 153, 111, 217, 182,
     234, 121,  79,  44,  14, 164,  22, 114, 195, 157,  11,
      69, 251, 171,  96,  21, 124, 122, 156,  32,  98,  78,
     140, 198, 212, 142, 167, 210, 235, 127, 193, 218,  78,
     125, 148,  61, 146, 190, 124, 214,  62, 182
    ]
  ));

  const metadata = {
    name: 'Test Token',
    symbol: 'TTT',
    uri: 'https://raw.githubusercontent.com/solana-developers/program-examples/new-examples/tokens/tokens/.assets/nft.json',
  };
  const vaultFeeInfoKey = PublicKey.findProgramAddressSync([
      Buffer.from("initialize"),
    ], 
    programId
  )[0];
  const splTokenMint = PublicKey.findProgramAddressSync([
      Buffer.from(pool_id),
      Buffer.from("create_token_pool")
    ], 
    programId
  )[0];
  const poolPair = PublicKey.findProgramAddressSync([
      sponsor.publicKey.toBuffer(),
      splTokenMint.toBuffer(),
      Buffer.from("pool")
    ], 
    programId
  );
  const metadataAccount = PublicKey.findProgramAddressSync([
      Buffer.from("metadata"),
      TOKEN_METADATA_PROGRAM_ID.toBuffer(),
      splTokenMint.toBuffer(),
    ], 
    TOKEN_METADATA_PROGRAM_ID
  )[0];
  const pool = poolPair[0];

  const poolNativeAccount = anchor.web3.PublicKey.findProgramAddressSync(
    [
      splTokenMint.toBuffer(),
      admin.publicKey.toBuffer(),
      Buffer.from("pool_native_account_seed"),
    ],
    programId
  )[0];

  const poolTokenAccount = getAssociatedTokenAddressSync(splTokenMint, poolNativeAccount, true);

  before(async() => {
    await connection.confirmTransaction(
      await connection.requestAirdrop(sponsor.publicKey, 1 * anchor.web3.LAMPORTS_PER_SOL),
      "confirmed"
    );
    let vaultFeeInfo;

    try {
      vaultFeeInfo = await program.account.vaultFeeInfo.fetch(vaultFeeInfoKey);
    } catch {}

    let transactionSignature;
    if (!vaultFeeInfo) {
      transactionSignature = await program.methods
      .initialize(
        vault, 
        dev, 
        40, 
        10, 
        new BN(LAUNCH_THRESHOLD).mul(new BN(LAMPORTS_PER_SOL)),
        30
      )
      .accounts({
        payer: admin.publicKey,
        vaultFeeInfo: vaultFeeInfoKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin.payer])
      .rpc();
      console.log(`initialize tx: ${transactionSignature}`);
    } else {
      transactionSignature = await program.methods.changeSettings(
        vault,
        dev, 
        40,
        10,
        new BN(LAUNCH_THRESHOLD).mul(new BN(LAMPORTS_PER_SOL)),
        30
      )
      .accounts({
        payer: admin.publicKey,
        vaultFeeInfo: vaultFeeInfoKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([admin.payer])
      .rpc();

      console.log(`changeSettings tx: ${transactionSignature}`);
    }
    await sleep(2 * 1000);

    let mintAccount = null;

    try {
      mintAccount = await getMint(provider.connection, splTokenMint);
    } catch {}

    const supply = new anchor.BN(1_000_000_000);
    if (!mintAccount) {
      let account_list = {
        payer: sponsor.publicKey,
        metadataAccount: metadataAccount,
        poolNativeAccount: poolNativeAccount,
        splTokenMint: splTokenMint,
        pool: pool,
        vaultFeeInfo: vaultFeeInfoKey,
        poolTokenAccount: poolTokenAccount,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID
      };
      transactionSignature = await program.methods
        .createTokenPool(
          pool_id,
          metadata.name, 
          metadata.symbol, 
          metadata.uri, 
          supply
        )
        .accounts(account_list)
        // .preInstructions([
        //   ComputeBudgetProgram.setComputeUnitLimit({ units: 400000 }),
        // ])
        .signers([sponsor])
        .rpc();
        console.log(`create token pool tx: ${transactionSignature}`);
        await sleep(2 * 1000);
    }
  });
});
