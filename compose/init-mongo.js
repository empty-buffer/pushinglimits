// Create a user for the application
db = db.getSiblingDB("metering_db");

// Create a user with read and write permissions
db.createUser({
  user: "operator",
  pwd: "dev_only_pass",
  roles: [
    {
      role: "readWrite",
      db: "metering_db",
    },
  ],
});

// Create indexes for better performance
db.items.createIndex({ name: 1 });
db.items.createIndex({ category: 1 });

print("Application user created successfully");
