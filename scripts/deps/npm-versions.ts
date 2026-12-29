type Packument = {
	versions: Record<
		string,
		{ deprecated?: string; dependencies?: Record<string, string> }
	>
}

async function fetchPackument(name: string): Promise<Packument> {
	const url = `https://registry.npmjs.org/${name.replace("/", "%2f")}`
	const response = await fetch(url, {
		headers: { Accept: "application/vnd.npm.install-v1+json" },
	})
	if (!response.ok) {
		throw new Error(`Failed to fetch ${url}: HTTP ${response.status}`)
	}
	return (await response.json()) as Packument
}

export async function fetchVersions(name: string): Promise<string[]> {
	const { versions } = await fetchPackument(name)
	return Object.entries(versions)
		.filter(([, metadata]) => metadata.deprecated === undefined)
		.map(([version]) => version)
}

export async function fetchDependencySpec(
	name: string,
	version: string,
	dependency: string,
): Promise<string> {
	const { versions } = await fetchPackument(name)
	const spec = versions[version]?.dependencies?.[dependency]
	if (spec === undefined) {
		throw new Error(`${name} ${version} does not depend on ${dependency}.`)
	}
	return spec
}
