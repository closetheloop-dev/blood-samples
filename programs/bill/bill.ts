export type Plan = "basic" | "pro" | "team";

export type PlanTerms = {
  base: number;
  seats: number;
  extra: number;
};

const PLANS: Record<Plan, PlanTerms> = {
  basic: { base: 1500, seats: 1, extra: 800 },
  pro: { base: 3000, seats: 3, extra: 1000 },
  team: { base: 5000, seats: 5, extra: 900 },
};

function terms(plan: Plan): PlanTerms {
  return PLANS[plan];
}

export type Coupon = "SAVE15" | "CREDIT500";

export function discountFor(coupon: Coupon | undefined, subtotal: number): number {
  if (coupon === "SAVE15") return Math.floor((subtotal * 15) / 100);
  if (coupon === "CREDIT500") return Math.min(500, subtotal);
  return 0;
}

export type Invoice = {
  subtotal: number;
  discount: number;
  tax: number;
  total: number;
};

class InputError extends Error {}

function parsePlan(name: string): Plan {
  if (name === "basic" || name === "pro" || name === "team") return name;
  throw new InputError("unknown plan");
}

function parseSeats(text: string): number {
  if (!/^\+?\d+$/.test(text)) throw new InputError("malformed line");
  const seatCount = BigInt(text);
  if (seatCount > 1_000_000n) throw new InputError("too many seats");
  if (seatCount === 0n) throw new InputError("zero seats");
  return Number(seatCount);
}

function parseCoupon(name: string): Coupon {
  if (name === "SAVE15" || name === "CREDIT500") return name;
  throw new InputError("unknown coupon");
}

export function roundHalfUp(numerator: number, denominator: number): number {
  return Math.floor((numerator * 2 + denominator) / (denominator * 2));
}

function invoiceOf(line: string): Invoice {
  const parts = line
    .split(/[ \t\n\f\r]+/)
    .filter((part) => part.length > 0);
  if (parts.length < 2 || parts.length > 3) throw new InputError("malformed line");
  const plan = parsePlan(parts[0]);
  const seats = parseSeats(parts[1]);
  let coupon: Coupon | undefined;
  if (parts.length === 3) {
    coupon = parseCoupon(parts[2]);
  }

  const planTerms = terms(plan);
  const extra = Math.max(0, seats - planTerms.seats) * planTerms.extra;
  const subtotal = planTerms.base + extra;
  const discount = discountFor(coupon, subtotal);
  const taxable = subtotal - discount;
  const tax = roundHalfUp(taxable * 20, 100);
  return { subtotal, discount, tax, total: taxable + tax };
}

function lines(text: string): string[] {
  if (text === "") return [];
  const split = text.split("\n");
  if (split[split.length - 1] === "") split.pop();
  return split.map((line) => (line.endsWith("\r") ? line.slice(0, -1) : line));
}

export type RunResult = { status: number; stdout: string; stderr: string };

export function run(text: string): RunResult {
  const out: string[] = [];
  const input = lines(text);
  for (let i = 0; i < input.length; i++) {
    try {
      out.push(JSON.stringify(invoiceOf(input[i])));
    } catch (error) {
      if (!(error instanceof InputError)) throw error;
      return {
        status: 2,
        stdout: "",
        stderr: `error: line ${i + 1}: ${error.message}\n`,
      };
    }
  }
  return { status: 0, stdout: out.map((line) => `${line}\n`).join(""), stderr: "" };
}

export function runBytes(bytes: Uint8Array): RunResult {
  let text: string;
  try {
    text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  } catch {
    return { status: 2, stdout: "", stderr: "error: input is not valid UTF-8\n" };
  }
  return run(text);
}

// Only the CLI entry point reads stdin; `bun test` imports the functions above.
if (import.meta.main) {
  const result = runBytes(new Uint8Array(await Bun.stdin.arrayBuffer()));
  process.stdout.write(result.stdout);
  process.stderr.write(result.stderr);
  process.exitCode = result.status;
}
