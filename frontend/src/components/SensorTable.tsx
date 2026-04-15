import type { SensorReading } from "@/types/iot";

interface SensorTableProps {
  readings: SensorReading[];
}

export function SensorTable({ readings }: SensorTableProps) {
  if (readings.length === 0) {
    return <p className="empty-state">No telemetry has been ingested yet.</p>;
  }

  return (
    <div className="table-wrap">
      <table className="sensor-table">
        <thead>
          <tr>
            <th>Device</th>
            <th>Temperature</th>
            <th>Humidity</th>
            <th>Timestamp</th>
          </tr>
        </thead>
        <tbody>
          {readings.map((reading, idx) => (
            <tr key={`${reading.deviceId}-${reading.timestamp}-${idx}`}>
              <td><span className="mono-chip">{reading.deviceId}</span></td>
              <td>{reading.temperature.toFixed(2)}°C</td>
              <td>{reading.humidity.toFixed(2)}%</td>
              <td className="muted-cell">{new Date(reading.timestamp).toLocaleString()}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
