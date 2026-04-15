"use client";

import { useState } from "react";

interface WalletStatusProps {
  initialAddress?: string;
  rewardsSummary?: number;
}

/**
 * Very lightweight placeholder for a Soroban/Stellar wallet connector.
 *
 * In a production implementation this component would integrate with
 * a browser wallet like Freighter or xBull to obtain the user's
 * Stellar address and sign Soroban transactions.
 */
export function WalletStatus({ initialAddress = "", rewardsSummary = 0 }: WalletStatusProps) {
  const [address, setAddress] = useState<string>(initialAddress);

  return (
    <section className="wallet-card panel">
      <h2 className="panel-title">Wallet & Rewards</h2>
      <p className="wallet-copy">Connected Stellar / Soroban address:</p>
      <input
        className="wallet-input"
        placeholder="G...your_stellar_address"
        value={address}
        onChange={(e) => setAddress(e.target.value)}
      />

      <div className="wallet-stat">
        <span className="wallet-stat-label">Total Earned</span>
        <span className="wallet-stat-value">{rewardsSummary} PULSE</span>
      </div>

      <p className="wallet-note">
        Next step: connect this card to a real Soroban contract reward query.
      </p>
    </section>
  );
}
