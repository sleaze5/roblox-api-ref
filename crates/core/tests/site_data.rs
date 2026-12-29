use std::path::Path;
use std::sync::LazyLock;

use rapi_core::api::access::access_tier;
use rapi_core::generate::pipeline::{Site, generate_site};
use rapi_core::model::{ApiType, CountKind, CoverageKind, MemberDetail, StatRecord, StatRef};
use rapi_core::paths::Paths;
use rapi_routes::{FacetKind, MemberKind};
use rapi_search::AccessTier;

static SITE: LazyLock<Site> = LazyLock::new(|| {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
	generate_site(&Paths::new(root)).expect("the site generates from data/ and diffs/")
});

fn record(id: &str) -> &'static StatRecord {
	SITE.stats
		.records
		.iter()
		.flat_map(|group| &group.records)
		.find(|record| record.id == id)
		.unwrap_or_else(|| panic!("no record {id}"))
}

fn count(kind: CountKind) -> (u32, u32) {
	let row = SITE
		.stats
		.counts
		.iter()
		.find(|row| row.kind == kind)
		.expect("every kind is counted");
	(row.current, row.removed)
}

fn len(count: usize) -> u32 {
	u32::try_from(count).expect("counts fit in 32 bits")
}

fn member_total() -> usize {
	SITE.api
		.classes
		.values()
		.map(|item| item.members.len())
		.sum()
}

#[test]
fn counts_the_current_classes_enums_and_data_types() {
	let api = &SITE.api;
	assert_eq!(
		count(CountKind::Class),
		(len(api.classes.len()), len(api.removed_classes().len()))
	);
	assert_eq!(count(CountKind::Enum).0, len(api.enums.len()));
	assert_eq!(count(CountKind::DataType).0, len(api.data_types.len()));
}

#[test]
fn counts_every_current_member_once_by_kind() {
	let counted: u32 = [
		CountKind::Property,
		CountKind::Method,
		CountKind::Event,
		CountKind::Callback,
	]
	.into_iter()
	.map(|kind| count(kind).0)
	.sum();
	assert_eq!(counted, len(member_total()));
}

#[test]
fn names_instance_as_the_class_with_the_most_subclasses() {
	let found = record("most-subclasses");
	assert_eq!(
		found.items,
		[StatRef::Class {
			name: "Instance".to_owned()
		}]
	);
	#[expect(clippy::cast_precision_loss, reason = "a subclass count")]
	let subclasses = SITE.api.classes["Instance"].subclasses.len() as f64;
	assert!((found.value - subclasses).abs() < f64::EPSILON);
}

#[test]
fn lists_every_class_that_ties_for_the_longest_name() {
	let longest = SITE
		.api
		.classes
		.keys()
		.map(String::len)
		.max()
		.unwrap_or_default();
	let ties = SITE
		.api
		.classes
		.keys()
		.filter(|name| name.len() == longest)
		.count();
	let found = record("longest-class-name");
	#[expect(clippy::cast_precision_loss, reason = "a name length")]
	let expected = longest as f64;
	assert!((found.value - expected).abs() < f64::EPSILON);
	assert_eq!(found.items.len(), ties);
}

#[test]
fn follows_the_class_count_back_through_every_update_oldest_first() {
	let trends = &SITE.stats.updates;
	assert_eq!(trends.len(), SITE.updates.len());
	assert_eq!(
		trends.last().map(|trend| &trend.version),
		SITE.updates.first().map(|update| &update.version)
	);
	assert_eq!(
		trends.last().map(|trend| trend.classes),
		Some(len(SITE.api.classes.len()))
	);
	for pair in trends.windows(2) {
		let tally = pair[1].tallies.class;
		assert_eq!(
			pair[1].classes,
			pair[0].classes + tally.added - tally.removed,
			"{}",
			pair[1].version
		);
	}
}

#[test]
fn sums_the_updates_of_each_year_and_of_each_month() {
	let added: u32 = SITE
		.stats
		.updates
		.iter()
		.map(|trend| trend.tallies.member().added)
		.sum();
	for periods in [&SITE.stats.years, &SITE.stats.months] {
		assert_eq!(
			periods.iter().map(|period| period.updates).sum::<u32>(),
			len(SITE.updates.len())
		);
		assert_eq!(
			periods
				.iter()
				.map(|period| period.tallies.member().added)
				.sum::<u32>(),
			added
		);
	}
}

#[test]
fn groups_months_across_years_from_january_to_december() {
	let months: Vec<&str> = SITE
		.stats
		.months
		.iter()
		.map(|month| month.period.as_str())
		.collect();
	let mut sorted = months.clone();
	sorted.sort_unstable();
	assert_eq!(months, sorted);
	assert!(months.len() <= 12);
}

#[test]
fn counts_every_comeback_once_in_a_batch_of_updates() {
	let batches: u32 = SITE.stats.comebacks.iter().map(|batch| batch.count).sum();
	assert!((f64::from(batches) - record("items-added-back").value).abs() < f64::EPSILON);
}

#[test]
fn splits_each_years_added_members_by_whether_scripts_can_use_them() {
	for year in &SITE.stats.access.years {
		let trend = SITE
			.stats
			.years
			.iter()
			.find(|trend| trend.period == year.period)
			.expect("a matching year");
		assert_eq!(
			year.added_open + year.added_restricted,
			trend.tallies.member().added,
			"{}",
			year.period
		);
	}
}

#[test]
fn counts_each_tag_as_many_times_as_the_index_lists_its_uses() {
	for (name, facet) in SITE.api.facets.of(FacetKind::Tag) {
		let row = SITE
			.stats
			.tags
			.iter()
			.find(|row| &row.name == name)
			.expect("every tag has a row");
		assert_eq!(row.current, len(facet.uses.len()), "{name}");
	}
}

#[test]
fn measures_description_coverage_against_every_current_class_and_enum() {
	let total = |kind: CoverageKind| {
		SITE.stats
			.docs
			.coverage
			.iter()
			.find(|row| row.kind == kind)
			.map(|row| row.total)
	};
	assert_eq!(
		total(CoverageKind::Class),
		Some(len(SITE.api.classes.len()))
	);
	assert_eq!(total(CoverageKind::Enum), Some(len(SITE.api.enums.len())));
}

#[test]
fn lists_only_classes_that_grew_largest_first() {
	for year in &SITE.stats.growth {
		let added: Vec<i64> = year.classes.iter().map(|item| item.added).collect();
		assert!(added.iter().all(|value| *value > 0), "{}", year.period);
		assert!(
			added.windows(2).all(|pair| pair[0] >= pair[1]),
			"{}",
			year.period
		);
	}
}

#[test]
fn puts_every_current_member_in_exactly_one_access_group() {
	let tiers = &SITE.stats.access.tiers;
	let grouped: u32 = tiers.iter().map(|row| row.kinds.total()).sum();
	assert_eq!(grouped, len(member_total()));
	assert_eq!(tiers[0].tier, AccessTier::Game);
	assert_eq!(tiers[0].kinds.total(), SITE.stats.access.now.scriptable);
}

fn type_names(ty: &ApiType) -> Vec<&str> {
	let mut names = vec![ty.name.as_str()];
	names.extend(ty.members.iter().flatten().flat_map(type_names));
	names
}

#[test]
fn lists_the_members_that_use_a_class_as_their_type() {
	let usages = &SITE.api.classes["BasePart"].used_by;
	assert_ne!(usages.as_slice(), []);
	for usage in usages {
		let member = SITE.api.classes[&usage.class_name]
			.members
			.iter()
			.find(|member| member.name == usage.member_name)
			.expect("a usage names a current member");
		let types: Vec<&ApiType> = match &member.detail {
			MemberDetail::Property { ty, .. } => vec![ty],
			MemberDetail::Event { .. } => member
				.parameters()
				.iter()
				.map(|parameter| &parameter.ty)
				.collect(),
			MemberDetail::Method { returns, .. } | MemberDetail::Callback { returns, .. } => member
				.parameters()
				.iter()
				.map(|parameter| &parameter.ty)
				.chain([returns])
				.collect(),
		};
		assert!(
			types
				.iter()
				.flat_map(|ty| type_names(ty))
				.any(|name| name == "BasePart"),
			"{}.{}",
			usage.class_name,
			usage.member_name
		);
	}
	assert!(
		SITE.api
			.classes
			.values()
			.any(|item| item.used_by.is_empty())
	);
	assert!(SITE.api.classes["Instance"].used_by.len() > 100);
}

#[test]
fn records_the_history_of_classes_members_and_enums() {
	let api = &SITE.api;
	let recorded = api
		.classes
		.values()
		.filter(|item| item.history.is_some())
		.count();
	assert!(recorded > 0);
	for item in api.classes.values() {
		if let Some(history) = &item.history {
			assert!(
				history.added.is_some() != history.added_before.is_some(),
				"{}",
				item.name
			);
		}
	}
}

#[test]
fn builds_a_search_index_that_decodes_to_the_same_data() {
	let bytes = SITE.search.encode();
	assert_eq!(
		rapi_search::IndexData::decode(&bytes).expect("the index decodes"),
		SITE.search
	);
}

#[test]
fn filters_search_results_by_who_can_use_them() {
	let engine = rapi_search::Engine::new(&SITE.search.encode()).expect("the index loads");
	for tier in AccessTier::FILTERS {
		let query = rapi_search::parse_query(&format!("is:property access:{}", tier.name()));
		let tiers: Vec<AccessTier> = engine
			.search(&query, usize::MAX)
			.iter()
			.map(|result| {
				let class = engine.name(engine.parent(result.entry).expect("a member has a class"));
				let name = engine.name(result.entry);
				let member = SITE.api.classes[class]
					.members
					.iter()
					.find(|member| member.name == name)
					.expect("the result is a member of its class");
				access_tier(member)
			})
			.collect();
		assert!(tiers.contains(&tier), "{}", tier.name());
		assert!(tiers.iter().all(|found| *found <= tier), "{}", tier.name());
	}
}

#[test]
fn counts_the_services_among_the_classes() {
	let services = SITE
		.api
		.classes
		.values()
		.filter(|item| item.tags.iter().any(|tag| tag == "Service"))
		.count();
	assert_eq!(count(CountKind::Service).0, len(services));
	assert!(count(CountKind::Service).1 <= count(CountKind::Class).1);
}

#[test]
fn spreads_every_class_member_and_enum_over_the_distributions() {
	let members_of = |kind: MemberKind| {
		SITE.api
			.classes
			.values()
			.flat_map(|item| &item.members)
			.filter(|member| member.kind() == kind)
			.count()
	};
	for distribution in &SITE.stats.distributions {
		let total: u32 = distribution.counts.iter().sum();
		let expected = match distribution.id.as_str() {
			"items-per-enum" => SITE.api.enums.len(),
			"parameters-per-method" => members_of(MemberKind::Method),
			"parameters-per-event" => members_of(MemberKind::Event),
			"parameters-per-callback" => members_of(MemberKind::Callback),
			id if id.ends_with("-per-class") => SITE.api.classes.len(),
			id => panic!("{id} has no expected total"),
		};
		assert_eq!(total, len(expected), "{}", distribution.id);
	}
}

#[test]
fn places_every_update_on_a_weekday_and_every_gap_in_a_bucket() {
	let updates = len(SITE.updates.len());
	let weekdays: u32 = SITE.stats.weekdays.iter().map(|day| day.updates).sum();
	let gaps: u32 = SITE.stats.gaps.iter().map(|gap| gap.updates).sum();
	assert_eq!(weekdays, updates);
	assert_eq!(gaps, updates - 1);
}

#[test]
fn splits_the_member_records_by_kind() {
	let most = SITE
		.api
		.classes
		.values()
		.map(|item| {
			item.members
				.iter()
				.filter(|member| member.kind() == MemberKind::Property)
				.count()
		})
		.max()
		.unwrap_or_default();
	#[expect(clippy::cast_precision_loss, reason = "a property count")]
	let expected = most as f64;
	assert!((record("most-property-members").value - expected).abs() < f64::EPSILON);
	assert!(record("fewest-method-parameters").ties.is_some());
	for kind in ["method", "event", "callback"] {
		record(&format!("longest-{kind}-parameter-name"));
	}
}
