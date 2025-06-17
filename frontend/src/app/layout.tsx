import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Sui Chain Monitor",
  description: "Sui blockchain transaction monitoring and analysis",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body className="antialiased">
        {children}
      </body>
    </html>
  );
}
