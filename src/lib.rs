use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkType {
    Maintenance,
    Lease,
    Inspection,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Technician {
    pub id: String,
    pub skills: BTreeSet<String>,
    pub shift_start: u32,
    pub shift_end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkOrder {
    pub id: String,
    pub property_id: String,
    pub kind: WorkType,
    pub priority: u32,
    pub available_at: u32,
    pub deadline: u32,
    pub duration: u32,
    pub required_skills: BTreeSet<String>,
    pub resource: Option<String>,
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub work_order_id: String,
    pub property_id: String,
    pub technician_id: String,
    pub start: u32,
    pub end: u32,
    pub resource: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredWork {
    pub work_order_id: String,
    pub reason: DeferredReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeferredReason {
    DependencyDeferred,
    NoQualifiedTechnician,
    NoAvailableSlot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub assignments: Vec<Assignment>,
    pub deferred: Vec<DeferredWork>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyIdentifier,
    DuplicateWorkOrder(String),
    DuplicateTechnician(String),
    InvalidDuration(String),
    InvalidDeadline(String),
    InvalidShift(String),
    DuplicateDependency(String),
    MissingDependency {
        work_order: String,
        dependency: String,
    },
    DependencyCycle,
}

pub fn schedule_work(
    orders: &[WorkOrder],
    technicians: &[Technician],
) -> Result<Schedule, ScheduleError> {
    validate_orders(orders)?;
    validate_technicians(technicians)?;
    ensure_acyclic(orders)?;

    let mut pending = orders.iter().collect::<Vec<_>>();
    pending.sort_by(order_precedence);
    let mut assignments = Vec::<Assignment>::new();
    let mut deferred = Vec::<DeferredWork>::new();

    while !pending.is_empty() {
        let mut next = Vec::new();
        for order in pending {
            if order.depends_on.iter().any(|dependency| {
                deferred
                    .iter()
                    .any(|item| item.work_order_id == *dependency)
            }) {
                deferred.push(DeferredWork {
                    work_order_id: order.id.clone(),
                    reason: DeferredReason::DependencyDeferred,
                });
                continue;
            }
            if !order.depends_on.iter().all(|dependency| {
                assignments
                    .iter()
                    .any(|item| item.work_order_id == *dependency)
            }) {
                next.push(order);
                continue;
            }

            let qualified = technicians
                .iter()
                .filter(|technician| order.required_skills.is_subset(&technician.skills))
                .collect::<Vec<_>>();
            if qualified.is_empty() {
                deferred.push(DeferredWork {
                    work_order_id: order.id.clone(),
                    reason: DeferredReason::NoQualifiedTechnician,
                });
                continue;
            }

            let dependency_end = order
                .depends_on
                .iter()
                .filter_map(|dependency| {
                    assignments
                        .iter()
                        .find(|item| item.work_order_id == *dependency)
                        .map(|item| item.end)
                })
                .max()
                .unwrap_or(0);
            let candidate = qualified
                .iter()
                .filter_map(|technician| {
                    earliest_slot(order, technician, dependency_end, &assignments).map(
                        |(start, end)| Assignment {
                            work_order_id: order.id.clone(),
                            property_id: order.property_id.clone(),
                            technician_id: technician.id.clone(),
                            start,
                            end,
                            resource: order.resource.clone(),
                        },
                    )
                })
                .min_by(|left, right| {
                    left.start
                        .cmp(&right.start)
                        .then_with(|| left.technician_id.cmp(&right.technician_id))
                });

            if let Some(assignment) = candidate {
                assignments.push(assignment);
            } else {
                deferred.push(DeferredWork {
                    work_order_id: order.id.clone(),
                    reason: DeferredReason::NoAvailableSlot,
                });
            }
        }
        pending = next;
    }

    assignments.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then_with(|| left.work_order_id.cmp(&right.work_order_id))
    });
    deferred.sort_by(|left, right| left.work_order_id.cmp(&right.work_order_id));
    Ok(Schedule {
        assignments,
        deferred,
    })
}

fn order_precedence(left: &&WorkOrder, right: &&WorkOrder) -> std::cmp::Ordering {
    right
        .priority
        .cmp(&left.priority)
        .then_with(|| left.deadline.cmp(&right.deadline))
        .then_with(|| left.available_at.cmp(&right.available_at))
        .then_with(|| left.id.cmp(&right.id))
}

fn earliest_slot(
    order: &WorkOrder,
    technician: &Technician,
    dependency_end: u32,
    assigned: &[Assignment],
) -> Option<(u32, u32)> {
    let mut start = order
        .available_at
        .max(dependency_end)
        .max(technician.shift_start);
    loop {
        let end = start.checked_add(order.duration)?;
        if end > order.deadline || end > technician.shift_end {
            return None;
        }
        let next_conflict_end = assigned
            .iter()
            .filter(|assignment| {
                let same_technician = assignment.technician_id == technician.id;
                let same_resource =
                    order.resource.is_some() && order.resource == assignment.resource;
                (same_technician || same_resource)
                    && start < assignment.end
                    && assignment.start < end
            })
            .map(|assignment| assignment.end)
            .min();
        if let Some(conflict_end) = next_conflict_end {
            start = conflict_end;
        } else {
            return Some((start, end));
        }
    }
}

fn validate_orders(orders: &[WorkOrder]) -> Result<BTreeMap<&str, &WorkOrder>, ScheduleError> {
    let mut by_id = BTreeMap::new();
    for order in orders {
        if order.id.trim().is_empty() || order.property_id.trim().is_empty() {
            return Err(ScheduleError::EmptyIdentifier);
        }
        if by_id.insert(order.id.as_str(), order).is_some() {
            return Err(ScheduleError::DuplicateWorkOrder(order.id.clone()));
        }
        if order.duration == 0 {
            return Err(ScheduleError::InvalidDuration(order.id.clone()));
        }
        if order.available_at >= order.deadline {
            return Err(ScheduleError::InvalidDeadline(order.id.clone()));
        }
        if order
            .resource
            .as_ref()
            .is_some_and(|resource| resource.trim().is_empty())
        {
            return Err(ScheduleError::EmptyIdentifier);
        }
        let mut dependencies = BTreeSet::new();
        for dependency in &order.depends_on {
            if !dependencies.insert(dependency) {
                return Err(ScheduleError::DuplicateDependency(order.id.clone()));
            }
        }
    }
    for order in orders {
        for dependency in &order.depends_on {
            if !by_id.contains_key(dependency.as_str()) {
                return Err(ScheduleError::MissingDependency {
                    work_order: order.id.clone(),
                    dependency: dependency.clone(),
                });
            }
        }
    }
    Ok(by_id)
}

fn validate_technicians(
    technicians: &[Technician],
) -> Result<BTreeMap<&str, &Technician>, ScheduleError> {
    let mut by_id = BTreeMap::new();
    for technician in technicians {
        if technician.id.trim().is_empty() {
            return Err(ScheduleError::EmptyIdentifier);
        }
        if by_id.insert(technician.id.as_str(), technician).is_some() {
            return Err(ScheduleError::DuplicateTechnician(technician.id.clone()));
        }
        if technician.shift_start >= technician.shift_end {
            return Err(ScheduleError::InvalidShift(technician.id.clone()));
        }
    }
    Ok(by_id)
}

fn ensure_acyclic(orders: &[WorkOrder]) -> Result<(), ScheduleError> {
    let mut indegree = orders
        .iter()
        .map(|order| (order.id.as_str(), order.depends_on.len()))
        .collect::<BTreeMap<_, _>>();
    let mut dependents = BTreeMap::<&str, Vec<&str>>::new();
    for order in orders {
        for dependency in &order.depends_on {
            dependents
                .entry(dependency.as_str())
                .or_default()
                .push(order.id.as_str());
        }
    }
    let mut ready = indegree
        .iter()
        .filter_map(|(id, degree)| (*degree == 0).then_some(*id))
        .collect::<BTreeSet<_>>();
    let mut visited = 0;
    while let Some(id) = ready.pop_first() {
        visited += 1;
        for dependent in dependents.get(id).into_iter().flatten() {
            let degree = indegree
                .get_mut(dependent)
                .expect("dependent work order exists");
            *degree -= 1;
            if *degree == 0 {
                ready.insert(dependent);
            }
        }
    }
    if visited == orders.len() {
        Ok(())
    } else {
        Err(ScheduleError::DependencyCycle)
    }
}

#[cfg(test)]
mod tests {
    use super::{DeferredReason, ScheduleError, Technician, WorkOrder, WorkType, schedule_work};
    use std::collections::BTreeSet;

    fn technician(id: &str, skills: &[&str], start: u32, end: u32) -> Technician {
        Technician {
            id: id.into(),
            skills: skills.iter().map(|skill| (*skill).into()).collect(),
            shift_start: start,
            shift_end: end,
        }
    }

    fn order(id: &str, skill: &str, duration: u32, deadline: u32) -> WorkOrder {
        WorkOrder {
            id: id.into(),
            property_id: "property-1".into(),
            kind: WorkType::Maintenance,
            priority: 1,
            available_at: 0,
            deadline,
            duration,
            required_skills: BTreeSet::from([skill.into()]),
            resource: None,
            depends_on: Vec::new(),
        }
    }

    #[test]
    fn schedules_lease_work_after_its_maintenance_dependency() {
        let mut repair = order("repair", "plumbing", 2, 20);
        repair.kind = WorkType::Maintenance;
        let mut lease = order("lease-signing", "leasing", 1, 20);
        lease.kind = WorkType::Lease;
        lease.depends_on.push("repair".into());
        let schedule = schedule_work(
            &[lease, repair],
            &[
                technician("tech-a", &["plumbing"], 0, 20),
                technician("agent-b", &["leasing"], 0, 20),
            ],
        )
        .expect("valid schedule");
        let repair = schedule
            .assignments
            .iter()
            .find(|assignment| assignment.work_order_id == "repair")
            .expect("repair assignment");
        let lease = schedule
            .assignments
            .iter()
            .find(|assignment| assignment.work_order_id == "lease-signing")
            .expect("lease assignment");
        assert!(lease.start >= repair.end);
        assert!(schedule.deferred.is_empty());
    }

    #[test]
    fn shared_equipment_and_technician_conflicts_are_serialized() {
        let mut first = order("boiler-check", "hvac", 3, 10);
        first.resource = Some("lift-1".into());
        let mut second = order("roof-inspection", "roofing", 2, 10);
        second.resource = Some("lift-1".into());
        let schedule = schedule_work(
            &[first, second],
            &[
                technician("tech-a", &["hvac"], 0, 10),
                technician("tech-b", &["roofing"], 0, 10),
            ],
        )
        .expect("valid schedule");
        let first = &schedule.assignments[0];
        let second = &schedule.assignments[1];
        assert!(first.end <= second.start || second.end <= first.start);
    }

    #[test]
    fn defers_unqualified_and_overdue_work() {
        let skilled = technician("tech-a", &["plumbing"], 0, 5);
        let unqualified = order("electrical", "electrical", 1, 5);
        let overdue = order("long-repair", "plumbing", 8, 5);
        let schedule = schedule_work(&[unqualified, overdue], &[skilled]).expect("valid input");
        assert!(schedule.assignments.is_empty());
        assert_eq!(
            schedule.deferred[0].reason,
            DeferredReason::NoQualifiedTechnician
        );
        assert_eq!(schedule.deferred[1].reason, DeferredReason::NoAvailableSlot);
    }

    #[test]
    fn rejects_missing_or_cyclic_dependencies() {
        let mut missing = order("a", "plumbing", 1, 10);
        missing.depends_on.push("absent".into());
        assert!(matches!(
            schedule_work(&[missing], &[]),
            Err(ScheduleError::MissingDependency { .. })
        ));

        let mut first = order("a", "plumbing", 1, 10);
        let mut second = order("b", "plumbing", 1, 10);
        first.depends_on.push("b".into());
        second.depends_on.push("a".into());
        assert_eq!(
            schedule_work(&[first, second], &[]),
            Err(ScheduleError::DependencyCycle)
        );
    }
}
