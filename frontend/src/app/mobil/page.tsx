import { getCars, formatRupiah } from "@/lib/api";

export default async function MobilPage() {
    const cars = await getCars();
    
    return (
        <main className="mx-auto max-w-5xl p-6">
            <h1 className="mb-6 text-2xl font-bold">Katalog Mobil</h1>
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                {cars.map((car) => (
                    <div key={car.id} className="rounded-lg border p-4">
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
                    </div>
                ))}
            </div>
        </main>
    );
}