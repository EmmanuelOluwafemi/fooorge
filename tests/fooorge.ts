import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Fooorge } from "../target/types/fooorge";
import { PublicKey, SystemProgram, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { assert } from "chai";

describe("fooorge", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Fooorge as Program<Fooorge>;

  const streamer = anchor.web3.Keypair.generate();
  const buyer = anchor.web3.Keypair.generate();
  
  // Hardcoded platform wallet from lib.rs
  const PLATFORM_WALLET = new PublicKey("GjPhToe9Z5Wp5W9tX5Wp5W9tX5Wp5W9tX5Wp5W9tX5Wp");

  let profilePda: PublicKey;
  let revenueVaultPda: PublicKey;
  let tierPda: PublicKey;
  let tierNftPda: PublicKey;

  before(async () => {
    // Airdrop SOL to streamer and buyer
    await provider.connection.requestAirdrop(streamer.publicKey, 10 * LAMPORTS_PER_SOL).then(confirmTx);
    await provider.connection.requestAirdrop(buyer.publicKey, 10 * LAMPORTS_PER_SOL).then(confirmTx);
  });

  const confirmTx = async (signature: string) => {
    const latestBlockhash = await provider.connection.getLatestBlockhash();
    await provider.connection.confirmTransaction({
      signature,
      ...latestBlockhash,
    });
  };

  it("Creates a profile", async () => {
    [profilePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("profile"), streamer.publicKey.toBuffer()],
      program.programId
    );

    [revenueVaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("revenue_vault"), streamer.publicKey.toBuffer()],
      program.programId
    );

    await program.methods
      .createProfile("streamer_handle", "Best streamer ever")
      .accounts({
        profile: profilePda,
        revenueVault: revenueVaultPda,
        authority: streamer.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([streamer])
      .rpc();

    const profile = await program.account.profile.fetch(profilePda);
    assert.equal(profile.handle, "streamer_handle");
    assert.equal(profile.bio, "Best streamer ever");
    assert.equal(profile.authority.toBase58(), streamer.publicKey.toBase58());
    assert.equal(profile.tierCount, 0);

    const vault = await program.account.revenueVault.fetch(revenueVaultPda);
    assert.equal(vault.authority.toBase58(), streamer.publicKey.toBase58());
    assert.equal(vault.totalRevenue.toNumber(), 0);
  });

  it("Creates a tier", async () => {
    const tierName = "VIP";
    [tierPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("tier"), profilePda.toBuffer(), Buffer.from(tierName)],
      program.programId
    );

    await program.methods
      .createTier(tierName, new anchor.BN(1 * LAMPORTS_PER_SOL), 10)
      .accounts({
        tier: tierPda,
        profile: profilePda,
        authority: streamer.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([streamer])
      .rpc();

    const tier = await program.account.tier.fetch(tierPda);
    assert.equal(tier.name, tierName);
    assert.equal(tier.price.toNumber(), 1 * LAMPORTS_PER_SOL);
    assert.equal(tier.maxSupply, 10);
    assert.equal(tier.currentSupply, 0);
    assert.equal(tier.profile.toBase58(), profilePda.toBase58());

    const profile = await program.account.profile.fetch(profilePda);
    assert.equal(profile.tierCount, 1);
  });

  it("Purchases a tier", async () => {
    [tierNftPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("tier_nft"), tierPda.toBuffer(), buyer.publicKey.toBuffer()],
      program.programId
    );

    const initialVaultBalance = await provider.connection.getBalance(revenueVaultPda);
    const initialPlatformBalance = await provider.connection.getBalance(PLATFORM_WALLET);

    await program.methods
      .purchaseTier()
      .accounts({
        tier: tierPda,
        profile: profilePda,
        tierNft: tierNftPda,
        revenueVault: revenueVaultPda,
        buyer: buyer.publicKey,
        platformWallet: PLATFORM_WALLET,
        systemProgram: SystemProgram.programId,
      })
      .signers([buyer])
      .rpc();

    const tier = await program.account.tier.fetch(tierPda);
    assert.equal(tier.currentSupply, 1);

    const tierNft = await program.account.tierNft.fetch(tierNftPda);
    assert.equal(tierNft.owner.toBase58(), buyer.publicKey.toBase58());
    assert.equal(tierNft.tier.toBase58(), tierPda.toBase58());

    // Verify balances
    // Price = 1 SOL
    const price = new anchor.BN(1 * LAMPORTS_PER_SOL);
    // Platform fee = 3%
    const platformFee = price.mul(new anchor.BN(3)).div(new anchor.BN(100));
    // Streamer amount = 97%
    const streamerAmount = price.sub(platformFee);

    const finalVaultBalance = await provider.connection.getBalance(revenueVaultPda);
    const finalPlatformBalance = await provider.connection.getBalance(PLATFORM_WALLET);

    // Use BN for comparison to avoid floating point issues
    assert.equal(
      new anchor.BN(finalVaultBalance).sub(new anchor.BN(initialVaultBalance)).toString(),
      streamerAmount.toString()
    );
    assert.equal(
      new anchor.BN(finalPlatformBalance).sub(new anchor.BN(initialPlatformBalance)).toString(),
      platformFee.toString()
    );

    const vault = await program.account.revenueVault.fetch(revenueVaultPda);
    assert.equal(vault.currentBalance.toString(), streamerAmount.toString());
    assert.equal(vault.totalRevenue.toString(), streamerAmount.toString());
  });

  it("Claims revenue", async () => {
    const initialStreamerBalance = await provider.connection.getBalance(streamer.publicKey);
    const initialVaultBalance = await provider.connection.getBalance(revenueVaultPda);

    assert.isAbove(initialVaultBalance, 0);

    await program.methods
      .claimRevenue()
      .accounts({
        revenueVault: revenueVaultPda,
        authority: streamer.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([streamer])
      .rpc();

    const finalStreamerBalance = await provider.connection.getBalance(streamer.publicKey);
    const finalVaultBalance = await provider.connection.getBalance(revenueVaultPda);

    assert.isBelow(finalVaultBalance, initialVaultBalance);
    // Streamer balance should increase by vault balance (minus tx fees)
    // Since we can't predict exact tx fee, we check if it increased significantly
    assert.isAbove(finalStreamerBalance, initialStreamerBalance);
    
    const vault = await program.account.revenueVault.fetch(revenueVaultPda);
    assert.equal(vault.currentBalance.toNumber(), 0);
  });

  it("Fails to purchase sold out tier", async () => {
    // Create a limited tier
    const limitedTierName = "Limited";
    const [limitedTierPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("tier"), profilePda.toBuffer(), Buffer.from(limitedTierName)],
      program.programId
    );

    await program.methods
      .createTier(limitedTierName, new anchor.BN(1 * LAMPORTS_PER_SOL), 1)
      .accounts({
        tier: limitedTierPda,
        profile: profilePda,
        authority: streamer.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([streamer])
      .rpc();

    // Buy 1 (Success)
    const buyer1 = anchor.web3.Keypair.generate();
    await provider.connection.requestAirdrop(buyer1.publicKey, 2 * LAMPORTS_PER_SOL).then(confirmTx);
    
    const [nft1] = PublicKey.findProgramAddressSync(
      [Buffer.from("tier_nft"), limitedTierPda.toBuffer(), buyer1.publicKey.toBuffer()],
      program.programId
    );

    await program.methods.purchaseTier()
      .accounts({
        tier: limitedTierPda,
        profile: profilePda,
        tierNft: nft1,
        revenueVault: revenueVaultPda,
        buyer: buyer1.publicKey,
        platformWallet: PLATFORM_WALLET,
        systemProgram: SystemProgram.programId,
      })
      .signers([buyer1])
      .rpc();

    // Buy 2 (Fail)
    const buyer2 = anchor.web3.Keypair.generate();
    await provider.connection.requestAirdrop(buyer2.publicKey, 2 * LAMPORTS_PER_SOL).then(confirmTx);

    const [nft2] = PublicKey.findProgramAddressSync(
      [Buffer.from("tier_nft"), limitedTierPda.toBuffer(), buyer2.publicKey.toBuffer()],
      program.programId
    );

    try {
      await program.methods.purchaseTier()
        .accounts({
          tier: limitedTierPda,
          profile: profilePda,
          tierNft: nft2,
          revenueVault: revenueVaultPda,
          buyer: buyer2.publicKey,
          platformWallet: PLATFORM_WALLET,
          systemProgram: SystemProgram.programId,
        })
        .signers([buyer2])
        .rpc();
      assert.fail("Should have failed with TierSoldOut");
    } catch (_err) {
      const err = _err as anchor.AnchorError;
      assert.include(err.message, "Tier is sold out");
    }
  });
});
