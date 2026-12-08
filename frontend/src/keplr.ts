import { SigningCosmWasmClient } from "@cosmjs/cosmwasm-stargate";
import { GasPrice } from "@cosmjs/stargate";

export const chainInfo = {
  chainId: import.meta.env.VITE_CHAIN_ID ?? "phoenix-1",
  chainName: "Terra",
  rpc: import.meta.env.VITE_RPC_URL ?? "https://terra-rpc.publicnode.com:443",
  rest: import.meta.env.VITE_REST_URL ?? "https://terra-lcd.publicnode.com",
  bip44: { coinType: 330 },
  bech32Config: {
    bech32PrefixAccAddr: "terra",
    bech32PrefixAccPub: "terrapub",
    bech32PrefixValAddr: "terravaloper",
    bech32PrefixValPub: "terravaloperpub",
    bech32PrefixConsAddr: "terravalcons",
    bech32PrefixConsPub: "terravalconspub"
  },
  stakeCurrency: { coinDenom: "LUNA", coinMinimalDenom: "uluna", coinDecimals: 6 },
  currencies: [{ coinDenom: "LUNA", coinMinimalDenom: "uluna", coinDecimals: 6 }],
  feeCurrencies: [{ coinDenom: "LUNA", coinMinimalDenom: "uluna", coinDecimals: 6, gasPriceStep: { low: 0.015, average: 0.025, high: 0.04 } }],
  features: ["cosmwasm"]
};

declare global { interface Window { keplr?: { experimentalSuggestChain(info: typeof chainInfo): Promise<void>; enable(chainId: string): Promise<void>; getOfflineSigner(chainId: string): any } } }

export async function connectKeplr(): Promise<{ address: string; client: SigningCosmWasmClient }> {
  if (!window.keplr) throw new Error("Keplr is not installed");
  await window.keplr.experimentalSuggestChain(chainInfo);
  await window.keplr.enable(chainInfo.chainId);
  const signer = window.keplr.getOfflineSigner(chainInfo.chainId);
  const [{ address }] = await signer.getAccounts();
  const client = await SigningCosmWasmClient.connectWithSigner(chainInfo.rpc, signer, { gasPrice: GasPrice.fromString("0.025uluna") });
  return { address, client };
}

export async function lockLuna(client: SigningCosmWasmClient, sender: string, vault: string, amountUluna: string) {
  return client.execute(sender, vault, { lock: {} }, "auto", "Lock LUNA and mint DSUSD", [{ denom: "uluna", amount: amountUluna }]);
}

export async function beginUnlock(client: SigningCosmWasmClient, sender: string, vault: string, dsusdToken: string, amount: string) {
  const hook = btoa(JSON.stringify({ burn_for_unlock: {} }));
  return client.execute(sender, dsusdToken, { send: { contract: vault, amount, msg: hook } }, "auto", "Burn DSUSD and start 24-day exit");
}
