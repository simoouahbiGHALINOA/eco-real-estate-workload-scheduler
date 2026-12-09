use eco_real_estate_workload_scheduler::{Technician, WorkOrder, WorkType, schedule_work};
use std::collections::BTreeSet;

fn main() {
    let orders = [
        WorkOrder {
            id: "hvac-inspection-204".into(),
            property_id: "property-204".into(),
            kind: WorkType::Inspection,
            priority: 8,
            available_at: 0,
            deadline: 360,
            duration: 90,
            required_skills: BTreeSet::from(["hvac".into()]),
            resource: Some("roof-access-kit".into()),
            depends_on: Vec::new(),
        },
        WorkOrder {
            id: "lease-renewal-204".into(),
            property_id: "property-204".into(),
            kind: WorkType::Lease,
            priority: 6,
            available_at: 0,
            deadline: 480,
            duration: 30,
            required_skills: BTreeSet::from(["leasing".into()]),
            resource: None,
            depends_on: vec!["hvac-inspection-204".into()],
        },
    ];
    let technicians = [
        Technician {
            id: "technician-7".into(),
            skills: BTreeSet::from(["hvac".into()]),
            shift_start: 0,
            shift_end: 480,
        },
        Technician {
            id: "leasing-agent-2".into(),
            skills: BTreeSet::from(["leasing".into()]),
            shift_start: 0,
            shift_end: 480,
        },
    ];
    match schedule_work(&orders, &technicians) {
        Ok(schedule) => {
            for assignment in schedule.assignments {
                println!(
                    "{}: {} handles {} on {}–{}",
                    assignment.work_order_id,
                    assignment.technician_id,
                    assignment.property_id,
                    assignment.start,
                    assignment.end
                );
            }
            if !schedule.deferred.is_empty() {
                eprintln!("Deferred work: {:?}", schedule.deferred);
            }
        }
        Err(error) => {
            eprintln!("scheduling failed: {error:?}");
            std::process::exit(1);
        }
    }
}
