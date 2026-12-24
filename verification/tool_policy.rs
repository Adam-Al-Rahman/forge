use vstd::prelude::*;

verus! {

pub enum Role {
    Reader,
    Contributor,
    Administrator,
}

pub enum Tool {
    ReadFile,
    WriteFile,
    ExecuteCommand,
    Unknown,
}

// The mathematical specification of our authorization policy.
pub open spec fn policy_allows(role: Role, tool: Tool) -> bool {
    match (role, tool) {
        (Role::Reader, Tool::ReadFile) => true,

        (Role::Contributor, Tool::ReadFile) => true,
        (Role::Contributor, Tool::WriteFile) => true,

        (Role::Administrator, Tool::ReadFile) => true,
        (Role::Administrator, Tool::WriteFile) => true,
        (Role::Administrator, Tool::ExecuteCommand) => true,

        _ => false,
    }
}

// The executable implementation must satisfy the specification.
pub fn authorize(
    role: Role,
    tool: Tool,
    remaining_budget: u64,
) -> (allowed: bool)
    ensures
        allowed == (
            remaining_budget > 0
            && policy_allows(role, tool)
        ),
        remaining_budget == 0 ==> !allowed,
{
    if remaining_budget == 0 {
        false
    } else {
        match (role, tool) {
            (Role::Reader, Tool::ReadFile) => true,

            (Role::Contributor, Tool::ReadFile) => true,
            (Role::Contributor, Tool::WriteFile) => true,

            (Role::Administrator, Tool::ReadFile) => true,
            (Role::Administrator, Tool::WriteFile) => true,
            (Role::Administrator, Tool::ExecuteCommand) => true,

            _ => false,
        }
    }
}

// Prove that unsupported tools are denied.
proof fn unknown_tools_are_denied()
    ensures
        !policy_allows(Role::Reader, Tool::Unknown),
        !policy_allows(Role::Contributor, Tool::Unknown),
        !policy_allows(Role::Administrator, Tool::Unknown),
{
}

// Prove that readers cannot modify files or execute commands.
proof fn reader_restrictions_hold()
    ensures
        !policy_allows(Role::Reader, Tool::WriteFile),
        !policy_allows(Role::Reader, Tool::ExecuteCommand),
{
}

// Contributors cannot execute commands.
proof fn contributor_cannot_execute()
    ensures
        !policy_allows(Role::Contributor, Tool::ExecuteCommand),
{
}

// Administrators can execute commands when the budget permits.
proof fn administrator_can_execute()
    ensures
        policy_allows(Role::Administrator, Tool::ExecuteCommand),
{
}

// Exercise the executable authorization function.
fn policy_examples() {
    let reader_read = authorize(Role::Reader, Tool::ReadFile, 1);
    assert(reader_read);

    let reader_write = authorize(Role::Reader, Tool::WriteFile, 1);
    assert(!reader_write);

    let contributor_write = authorize(Role::Contributor, Tool::WriteFile, 1);
    assert(contributor_write);

    let contributor_execute =
        authorize(Role::Contributor, Tool::ExecuteCommand, 1);
    assert(!contributor_execute);

    let administrator_execute =
        authorize(Role::Administrator, Tool::ExecuteCommand, 1);
    assert(administrator_execute);

    let unknown_tool = authorize(Role::Administrator, Tool::Unknown, 1);
    assert(!unknown_tool);

    let exhausted_budget =
        authorize(Role::Administrator, Tool::ExecuteCommand, 0);
    assert(!exhausted_budget);
}

fn main() {
    policy_examples();
}

}
