import { Suspense } from "react";
import Link from "next/link";
import { getCars, formatRupiah } from "@/lib/api";

async function CarList() {
  const cars = await getCars();

  return (
    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {cars.map((car) => (
        <Link
          key={car.id}
          href={`/mobil/${car.id}`}
          className="rounded-lg border p-4 hover:shadow"
        >
          <h2 className="text-lg font-semibold">
            {car.brand} {car.model}
          </h2>
          <p className="text-sm text-gray-500">Tahun {car.year}</p>
          <p className="mt-2 font-bold">{formatRupiah(car.price)}</p>
          {car.sold && (
            <span className="mt-2 inline-block rounded bg-red-100 px-2 py-1 text-xs text-red-700">
              Terjual
            </span>
          )}
        </Link>
      ))}
    </div>
  );
}

export default function MobilPage() {
  return (
    <main className="mx-auto max-w-5xl p-6">
      <h1 className="mb-6 text-2xl font-bold">Katalog Mobil</h1>
      <Suspense fallback={<p className="text-gray-500">Memuat data mobil...</p>}>
        <CarList />
      </Suspense>
    </main>
  );
}