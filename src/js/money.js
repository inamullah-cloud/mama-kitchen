// Amounts are whole paisa everywhere except on screen.

/** Returns paisa, or null when the text is not a valid amount. */
export function toPaisa(text) {
  const match = /^(\d+)(?:\.(\d{1,2}))?$/.exec(text.trim());
  if (!match) return null;
  const [, rupees, paisa = ""] = match;
  return Number(rupees) * 100 + Number(paisa.padEnd(2, "0"));
}

export function formatRupees(paisa) {
  const digits = paisa % 100 === 0 ? 0 : 2;
  const amount = (paisa / 100).toLocaleString("en-PK", {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });
  return `Rs. ${amount}`;
}

export const toInputValue = (paisa) =>
  (paisa / 100).toFixed(paisa % 100 === 0 ? 0 : 2);
