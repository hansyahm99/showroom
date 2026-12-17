export type Car = {
  id: number;
  brand: string;
  model: string;
  year: number;
  price: number;
  sold: boolean;
};

const API_URL = process.env.API_URL ?? "http://localhost:3001";

export async function getCars(): Promise<Car[]> {
  const res = await fetch(`${API_URL}/api/cars`, { cache: "no-store" });
  if (!res.ok) {
    throw new Error("Gagal mengambil data mobil");
  }
  return res.json();
}

export async function getCar(id: string): Promise<Car | null> {
  const res = await fetch(`${API_URL}/api/cars/${encodeURIComponent(id)}`, {
    cache: "no-store",
  });
  if (res.status === 404 || res.status === 400) return null;
  if (!res.ok) {
    throw new Error("Gagal mengambil data mobil");
  }
  return res.json();
}

export function formatRupiah(value: number): string {
  return new Intl.NumberFormat("id-ID", {
    style: "currency",
    currency: "IDR",
    maximumFractionDigits: 0,
  }).format(value);
}