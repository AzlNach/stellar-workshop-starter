export interface SensorReading {
  deviceId: string;
  temperature: number;
  humidity: number;
  timestamp: string; // ISO8601
}

export interface DeviceRewardSummary {
  deviceId: string;
  totalRewards: number;
}

export interface WalletRewardsSummary {
  address: string;
  totalRewards: number;
  devices: DeviceRewardSummary[];
}
