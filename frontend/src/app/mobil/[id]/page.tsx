import { Suspense } from "react";
import Link from "next/link";
import { notFound } from "next/navigation";
import { getCar, formatRupiah } from "@/lib/api";

async function DetailMobil({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const car = await getCar(id);

  if (!car) {
    notFound();
  }

  return (
    <>
      <h1 className="mt-4 text-3xl font-bold">
        {car.brand} {car.model}
      </h1>

      <dl className="mt-6 grid grid-cols-2 gap-4 rounded-lg border p-4">
        <div>
          <dt className="text-sm text-gray-500">Tahun</dt>
          <dd className="font-semibold">{car.year}</dd>
        </div>
        <div>
          <dt className="text-sm text-gray-500">Harga</dt>
          <dd className="font-semibold">{formatRupiah(car.price)}</dd>
        </div>
        <div>
          <dt className="text-sm text-gray-500">Status</dt>
          <dd className="font-semibold">{car.sold ? "Terjual" : "Tersedia"}</dd>
        </div>
      </dl>
    </>
  );
}

export default function DetailMobilPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  return (
    <main className="mx-auto max-w-3xl p-6">
      <Link href="/mobil" className="text-sm text-blue-600 hover:underline">
        ← Kembali ke katalog
      </Link>
      <Suspense fallback={<p className="mt-4 text-gray-500">Memuat...</p>}>
        <DetailMobil params={params} />
      </Suspense>
    </main>
  );
}