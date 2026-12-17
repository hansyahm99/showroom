import Link from "next/link";

export default function Home() {
  return (
    <main className="mx-auto max-w-3xl p-6">
      <h1 className="text-3xl font-bold">Showroom Mobil</h1>
      <Link
        href="/mobil"
        className="mt-4 inline-block text-blue-600 hover:underline"
      >
        Lihat katalog mobil →
      </Link>
    </main>
  );
}