import type { ReactNode } from "react";
import "./globals.css";

export const metadata = {
  title: "PulseNet | DePIN IoT-to-Earn",
  description: "PulseNet dashboard for real-time IoT telemetry and Soroban reward visibility.",
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body className="pulsenet-body">
        <main className="pulsenet-shell">{children}</main>
      </body>
    </html>
  );
}
