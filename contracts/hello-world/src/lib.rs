#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, Env, String, Vec,
};

#[derive(Clone)]
#[contracttype]
pub struct Course {
    pub name: String,
    pub max_students: u32,
    pub students: Vec<Address>,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Course(u32),
}

#[contract]
pub struct CourseRegistrationContract;

#[contractimpl]
impl CourseRegistrationContract {

    pub fn create_course(
        env: Env,
        course_id: u32,
        name: String,
        max_students: u32,
    ) {
        let course = Course {
            name,
            max_students,
            students: Vec::new(&env),
        };

        env.storage()
            .persistent()
            .set(&DataKey::Course(course_id), &course);
    }

    pub fn register_course(
        env: Env,
        course_id: u32,
        student: Address,
    ) {
        student.require_auth();

        let key = DataKey::Course(course_id);

        let mut course: Course = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap();

        if course.students.len() >= course.max_students {
            panic!("Course is full");
        }

        for s in course.students.iter() {
            if s == student {
                panic!("Already registered");
            }
        }

        course.students.push_back(student);

        env.storage()
            .persistent()
            .set(&key, &course);
    }

    pub fn drop_course(
        env: Env,
        course_id: u32,
        student: Address,
    ) {
        student.require_auth();

        let key = DataKey::Course(course_id);

        let mut course: Course = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap();

        let mut updated = Vec::new(&env);

        for s in course.students.iter() {
            if s != student {
                updated.push_back(s);
            }
        }

        course.students = updated;

        env.storage()
            .persistent()
            .set(&key, &course);
    }

    pub fn get_students(
        env: Env,
        course_id: u32,
    ) -> Vec<Address> {
        let course: Course = env
            .storage()
            .persistent()
            .get(&DataKey::Course(course_id))
            .unwrap();

        course.students
    }
}